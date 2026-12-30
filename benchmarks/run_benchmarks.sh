#!/usr/bin/env bash
set -euo pipefail

# Reproducible Blood vs Rust benchmark runner (Round 1 + Round 2).
# Stores generated datasets and compiled binaries under WORK_DIR
# (default: ~/blood-vs-rust-bench-run) to keep the repository lightweight.
#
# Usage:
#   bash benchmarks/run_benchmarks.sh                  # all 11 benchmarks
#   SUITE=round1 bash benchmarks/run_benchmarks.sh     # 01..06 only
#   SUITE=round2 bash benchmarks/run_benchmarks.sh     # 07..11 only

export PATH="$HOME/.blood/bin:$HOME/.cargo/bin:$PATH"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK_DIR="${WORK_DIR:-$HOME/blood-vs-rust-bench-run}"
SUITE="${SUITE:-all}"
RUNS="${RUNS:-10}"
WARMUP="${WARMUP:-1}"

mkdir -p "$WORK_DIR/data" "$WORK_DIR/bin/blood" "$WORK_DIR/bin/rust" "$WORK_DIR/bin/rust_chk"

echo "Repo benchmarks : $REPO_ROOT"
echo "Work directory  : $WORK_DIR"
echo "Suite           : $SUITE"
echo "Warmup / Runs   : $WARMUP / $RUNS"

for tool in blood rustc python3; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "error: required tool '$tool' not found in PATH" >&2
    exit 1
  fi
done

WORDS_500M="$WORK_DIR/data/words_500m.txt"
if [ ! -f "$WORDS_500M" ] || [ "$(stat -c %s "$WORDS_500M")" -lt 524288000 ]; then
  echo "Generating deterministic 500 MiB text file at $WORDS_500M..."
  rustc -C opt-level=3 "$REPO_ROOT/gen_data.rs" -o "$WORK_DIR/bin/gen_data"
  "$WORK_DIR/bin/gen_data" "$WORDS_500M" 524288000
fi

if [ "$SUITE" = "all" ] || [ "$SUITE" = "round2" ]; then
  ORDERS_CSV="$WORK_DIR/data/orders_2m.csv"
  ACCESS_LOG="$WORK_DIR/data/access_2m.log"
  if [ ! -f "$ORDERS_CSV" ] || [ ! -f "$ACCESS_LOG" ]; then
    echo "Generating realistic CSV and access-log datasets..."
    rustc -C opt-level=3 "$REPO_ROOT/gen_real_data.rs" -o "$WORK_DIR/bin/gen_real_data"
    [ -f "$ORDERS_CSV" ] || "$WORK_DIR/bin/gen_real_data" csv "$ORDERS_CSV" 2000000
    [ -f "$ACCESS_LOG" ] || "$WORK_DIR/bin/gen_real_data" log "$ACCESS_LOG" 2000000
  fi
fi

python3 - "$REPO_ROOT" "$WORK_DIR" "$SUITE" "$WARMUP" "$RUNS" << 'PY'
import json
import os
import re
import statistics
import subprocess
import sys
import time

repo_root, work_dir, suite, warmup_s, runs_s = sys.argv[1:6]
WARMUP = int(warmup_s)
RUNS = int(runs_s)

words_500m = os.path.join(work_dir, "data", "words_500m.txt")
orders_csv = os.path.join(work_dir, "data", "orders_2m.csv")
access_log = os.path.join(work_dir, "data", "access_2m.log")

ROUND1 = [
    ("01_primes",   ["10000000"]),
    ("02_matmul",   ["1000"]),
    ("03_sort",     ["10000000"]),
    ("04_wordfreq", [words_500m]),
    ("05_alloc",    ["10000000"]),
    ("06_parallel", ["2000000"]),
]
ROUND2 = [
    ("07_wordfreq_secure", [words_500m]),
    ("08_csv_pipeline",    [orders_csv]),
    ("09_log_analyzer",    [access_log]),
    ("10_sha256_file",     [words_500m]),
    ("11_http_parser",     ["5000000"]),
]

if suite == "round1":
    WORKLOADS = ROUND1
elif suite == "round2":
    WORKLOADS = ROUND2
else:
    WORKLOADS = ROUND1 + ROUND2

def run_cmd_timed(cmd, cwd=None, env=None):
    t0 = time.perf_counter()
    p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    dt = time.perf_counter() - t0
    if p.returncode != 0:
        raise RuntimeError(f"Command failed ({p.returncode}): {cmd}\nSTDOUT:\n{p.stdout}\nSTDERR:\n{p.stderr}")
    return dt

def run_with_rss(cmd):
    t0 = time.perf_counter()
    p = subprocess.run(["/usr/bin/time", "-v"] + cmd, capture_output=True, text=True)
    dt = time.perf_counter() - t0
    if p.returncode != 0:
        raise RuntimeError(f"Benchmark failed ({p.returncode}): {cmd}\nSTDOUT:\n{p.stdout}\nSTDERR:\n{p.stderr}")
    m = re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)", p.stderr)
    rss_kb = int(m.group(1)) if m else -1
    return dt, rss_kb, p.stdout.strip()

def stripped_size(path):
    tmp = "/tmp/_strip_check_bench"
    subprocess.run(["cp", path, tmp], check=True)
    subprocess.run(["strip", tmp], check=True)
    sz = os.path.getsize(tmp)
    os.remove(tmp)
    return sz

base_env = os.environ.copy()
results = {"meta": {"suite": suite, "runs": RUNS, "warmup": WARMUP, "interleaved": True}, "builds": {}, "workloads": {}}

print("=== CLEAN RELEASE BUILDS ===", flush=True)
for name, _ in WORKLOADS:
    results["builds"][name] = {}

    b_out = os.path.join(work_dir, "bin", "blood", name)
    if os.path.exists(b_out): os.remove(b_out)
    b_env = base_env.copy()
    b_env["BLOOD_CPU"] = "native"
    b_env["BLOOD_OBJ_CACHE"] = "0"
    dt = run_cmd_timed(
        ["blood", "build", "--release", "--opt", "3", "--lto", "thin", "-o", b_out, "--no-color"],
        cwd=os.path.join(repo_root, "blood", name),
        env=b_env,
    )
    bsz = os.path.getsize(b_out)
    results["builds"][name]["blood"] = {"compile_s": dt, "binary_bytes": bsz, "stripped_bytes": bsz}
    print(f"build {name:20s} blood    : {dt:.3f}s  {bsz:,} B", flush=True)

    r_out = os.path.join(work_dir, "bin", "rust", name)
    if os.path.exists(r_out): os.remove(r_out)
    dt = run_cmd_timed(
        ["rustc", "-C", "opt-level=3", "-C", "lto=thin", "-C", "target-cpu=native",
         os.path.join(repo_root, "rust", f"{name}.rs"), "-o", r_out],
        env=base_env,
    )
    rsz = os.path.getsize(r_out)
    rsz_s = stripped_size(r_out)
    results["builds"][name]["rust"] = {"compile_s": dt, "binary_bytes": rsz, "stripped_bytes": rsz_s}
    print(f"build {name:20s} rust     : {dt:.3f}s  {rsz:,} B (stripped {rsz_s:,} B)", flush=True)

    rc_out = os.path.join(work_dir, "bin", "rust_chk", name)
    if os.path.exists(rc_out): os.remove(rc_out)
    dt = run_cmd_timed(
        ["rustc", "-C", "opt-level=3", "-C", "lto=thin", "-C", "target-cpu=native",
         "-C", "overflow-checks=yes",
         os.path.join(repo_root, "rust", f"{name}.rs"), "-o", rc_out],
        env=base_env,
    )
    rcsz = os.path.getsize(rc_out)
    rcsz_s = stripped_size(rc_out)
    results["builds"][name]["rust_chk"] = {"compile_s": dt, "binary_bytes": rcsz, "stripped_bytes": rcsz_s}
    print(f"build {name:20s} rust_chk : {dt:.3f}s  {rcsz:,} B (stripped {rcsz_s:,} B)", flush=True)

configs = ["blood", "rust", "rust_chk"]
print(f"\n=== BENCHMARKS ({WARMUP} warmup + {RUNS} interleaved runs) ===", flush=True)
for name, args in WORKLOADS:
    print(f"\n--- {name} args={args} ---", flush=True)
    outputs = {}
    for cfg in configs:
        bin_path = os.path.join(work_dir, "bin", cfg, name)
        out = ""
        for _ in range(WARMUP):
            dt, rss, out = run_with_rss([bin_path] + args)
            print(f"  warmup {cfg:8s}: {dt:.4f}s  rss={rss} KB  out={out}", flush=True)
        outputs[cfg] = out

    if not (outputs["blood"] == outputs["rust"] == outputs["rust_chk"]):
        raise RuntimeError(f"Output mismatch on {name}: {outputs}")

    times = {cfg: [] for cfg in configs}
    rsss = {cfg: [] for cfg in configs}
    for i in range(RUNS):
        order = configs[i % len(configs):] + configs[:i % len(configs)]
        for cfg in order:
            bin_path = os.path.join(work_dir, "bin", cfg, name)
            dt, rss, out = run_with_rss([bin_path] + args)
            if out != outputs["blood"]:
                raise RuntimeError(f"Output mismatch on {name}/{cfg} run {i}: {out} != {outputs['blood']}")
            times[cfg].append(dt)
            rsss[cfg].append(rss)

    w_res = {"args": args, "output": outputs["blood"], "match": True, "results": {}}
    for cfg in configs:
        ts, rs = times[cfg], rsss[cfg]
        s = {
            "time_median_s": statistics.median(ts),
            "time_min_s": min(ts),
            "time_max_s": max(ts),
            "times_s": ts,
            "rss_median_kb": statistics.median(rs),
            "rss_min_kb": min(rs),
            "rss_max_kb": max(rs),
        }
        w_res["results"][cfg] = s
        print(
            f"  RESULT {cfg:8s}: med={s['time_median_s']:.4f}s  min={s['time_min_s']:.4f}s  "
            f"max={s['time_max_s']:.4f}s  rss_med={s['rss_median_kb']:.0f} KB",
            flush=True,
        )
    results["workloads"][name] = w_res

out_json = os.path.join(work_dir, f"results_{suite}.json")
with open(out_json, "w") as f:
    json.dump(results, f, indent=2)
print(f"\nSaved results to {out_json}", flush=True)
PY
