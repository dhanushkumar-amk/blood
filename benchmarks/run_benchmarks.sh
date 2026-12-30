#!/usr/bin/env bash
set -euo pipefail

# Reproducible Blood vs Rust benchmark runner.
# Stores the generated 500 MiB dataset and compiled binaries under WORK_DIR
# (default: ~/blood-vs-rust-bench-run) to keep the repository clean and fast on WSL ext4.

export PATH="$HOME/.blood/bin:$HOME/.cargo/bin:$PATH"

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK_DIR="${WORK_DIR:-$HOME/blood-vs-rust-bench-run}"
RUNS="${RUNS:-10}"
WARMUP="${WARMUP:-1}"

mkdir -p "$WORK_DIR/data" "$WORK_DIR/bin/blood" "$WORK_DIR/bin/rust" "$WORK_DIR/bin/rust_chk"

echo "Repo benchmarks : $REPO_ROOT"
echo "Work directory  : $WORK_DIR"
echo "Warmup / Runs   : $WARMUP / $RUNS"

for tool in blood rustc python3; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "error: required tool '$tool' not found in PATH" >&2
    exit 1
  fi
done

DATA_FILE="$WORK_DIR/data/words_500m.txt"
if [ ! -f "$DATA_FILE" ] || [ "$(stat -c %s "$DATA_FILE")" -lt 524288000 ]; then
  echo "Generating deterministic 500 MiB text file at $DATA_FILE..."
  rustc -C opt-level=3 "$REPO_ROOT/gen_data.rs" -o "$WORK_DIR/bin/gen_data"
  "$WORK_DIR/bin/gen_data" "$DATA_FILE" 524288000
fi

python3 - "$REPO_ROOT" "$WORK_DIR" "$DATA_FILE" "$WARMUP" "$RUNS" << 'PY'
import json
import os
import re
import statistics
import subprocess
import sys
import time

repo_root, work_dir, data_500m, warmup_s, runs_s = sys.argv[1:6]
WARMUP = int(warmup_s)
RUNS = int(runs_s)

WORKLOADS = [
    ("01_primes",   ["10000000"]),
    ("02_matmul",   ["1000"]),
    ("03_sort",     ["10000000"]),
    ("04_wordfreq", [data_500m]),
    ("05_alloc",    ["10000000"]),
    ("06_parallel", ["2000000"]),
]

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

base_env = os.environ.copy()
results = {
    "meta": {
        "data_500m_bytes": os.path.getsize(data_500m),
        "runs": RUNS,
        "warmup": WARMUP,
        "interleaved": True,
    },
    "builds": {},
    "workloads": {},
}

print("=== CLEAN RELEASE BUILDS ===", flush=True)
for name, _ in WORKLOADS:
    results["builds"][name] = {}

    b_out = os.path.join(work_dir, "bin", "blood", name)
    if os.path.exists(b_out):
        os.remove(b_out)
    b_env = base_env.copy()
    b_env["BLOOD_CPU"] = "native"
    b_env["BLOOD_OBJ_CACHE"] = "0"
    dt = run_cmd_timed(
        ["blood", "build", "--release", "--opt", "3", "--lto", "thin", "-o", b_out, "--no-color"],
        cwd=os.path.join(repo_root, "blood", name),
        env=b_env,
    )
    results["builds"][name]["blood"] = {"compile_s": dt, "binary_bytes": os.path.getsize(b_out)}
    print(f"build {name} blood    : {dt:.3f}s  {os.path.getsize(b_out):,} B", flush=True)

    r_out = os.path.join(work_dir, "bin", "rust", name)
    if os.path.exists(r_out):
        os.remove(r_out)
    dt = run_cmd_timed(
        ["rustc", "-C", "opt-level=3", "-C", "lto=thin", "-C", "target-cpu=native",
         os.path.join(repo_root, "rust", f"{name}.rs"), "-o", r_out],
        env=base_env,
    )
    results["builds"][name]["rust"] = {"compile_s": dt, "binary_bytes": os.path.getsize(r_out)}
    print(f"build {name} rust     : {dt:.3f}s  {os.path.getsize(r_out):,} B", flush=True)

    rc_out = os.path.join(work_dir, "bin", "rust_chk", name)
    if os.path.exists(rc_out):
        os.remove(rc_out)
    dt = run_cmd_timed(
        ["rustc", "-C", "opt-level=3", "-C", "lto=thin", "-C", "target-cpu=native",
         "-C", "overflow-checks=yes",
         os.path.join(repo_root, "rust", f"{name}.rs"), "-o", rc_out],
        env=base_env,
    )
    results["builds"][name]["rust_chk"] = {"compile_s": dt, "binary_bytes": os.path.getsize(rc_out)}
    print(f"build {name} rust_chk : {dt:.3f}s  {os.path.getsize(rc_out):,} B", flush=True)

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

out_json = os.path.join(work_dir, "results.json")
with open(out_json, "w") as f:
    json.dump(results, f, indent=2)
print(f"\nSaved results to {out_json}", flush=True)
PY
