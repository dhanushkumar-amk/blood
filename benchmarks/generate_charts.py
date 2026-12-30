#!/usr/bin/env python3
"""Generate crisp, zero-dependency SVG bar charts from benchmark JSON files."""

import json
import os
from html import escape

HERE = os.path.dirname(os.path.abspath(__file__))
CHARTS_DIR = os.path.join(HERE, "charts")
os.makedirs(CHARTS_DIR, exist_ok=True)

# Colorblind-friendly palette
COLORS = {
    "Blood 0.0.28": "#d93848",
    "Rust 1.101.0": "#3b82f6",
    "Rust (overflow-checked)": "#64748b",
    "Rust (idiomatic crate)": "#0ea5a4",
}

def load_json(name):
    with open(os.path.join(HERE, name), "r", encoding="utf-8") as f:
        return json.load(f)

def render_grouped_bars(out_name, title, subtitle, groups, series_names, unit="s", fmt="{:.3f}"):
    width = 860
    left_pad = 195
    right_pad = 90
    top_pad = 92
    bottom_pad = 42
    bar_h = 16
    bar_gap = 4
    group_gap = 20

    n_series = len(series_names)
    # Count max visible bars per group for spacing
    group_heights = []
    for _, values in groups:
        cnt = sum(1 for v in values if v is not None)
        group_heights.append(cnt * bar_h + max(0, cnt - 1) * bar_gap)

    chart_h = sum(group_heights) + max(0, len(groups) - 1) * group_gap
    height = top_pad + chart_h + bottom_pad
    plot_w = width - left_pad - right_pad

    max_val = max(v for _, vals in groups for v in vals if v is not None)
    max_val = max(max_val, 1e-6) * 1.12

    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
        '<defs><style>',
        '  .title { font: 700 18px -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; fill: #1f2328; }',
        '  .sub { font: 400 12px -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; fill: #59636e; }',
        '  .glabel { font: 600 12.5px -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; fill: #1f2328; }',
        '  .vlabel { font: 500 11px ui-monospace, SFMono-Regular, Menlo, Consolas, monospace; fill: #1f2328; }',
        '  .tick { font: 400 10.5px -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; fill: #59636e; }',
        '  .leg { font: 500 11.5px -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif; fill: #1f2328; }',
        '</style></defs>',
        f'<rect x="0.5" y="0.5" width="{width-1}" height="{height-1}" rx="10" fill="#ffffff" stroke="#d0d7de"/>',
        f'<text x="24" y="30" class="title">{escape(title)}</text>',
        f'<text x="24" y="48" class="sub">{escape(subtitle)}</text>',
    ]

    # Legend
    lx = 24
    ly = 70
    for s in series_names:
        c = COLORS[s]
        lines.append(f'<rect x="{lx}" y="{ly-10}" width="12" height="12" rx="3" fill="{c}"/>')
        lines.append(f'<text x="{lx+17}" y="{ly}" class="leg">{escape(s)}</text>')
        lx += 28 + len(s) * 6.8 + 14

    # Vertical gridlines
    ticks = 5
    for i in range(ticks + 1):
        tv = (max_val * i) / ticks
        tx = left_pad + (plot_w * i) / ticks
        lines.append(f'<line x1="{tx:.1f}" y1="{top_pad-6}" x2="{tx:.1f}" y2="{top_pad+chart_h+4}" stroke="#eaeef2" stroke-width="1"/>')
        lbl = f"{tv:.2f}{unit}" if unit == "s" else (f"{tv:.0f} {unit}" if tv >= 10 else f"{tv:.1f} {unit}")
        lines.append(f'<text x="{tx:.1f}" y="{height-18}" text-anchor="middle" class="tick">{escape(lbl)}</text>')

    # Bars
    y = top_pad
    for (gname, vals), gh in zip(groups, group_heights):
        mid_y = y + gh / 2 + 4
        lines.append(f'<text x="{left_pad-12}" y="{mid_y:.1f}" text-anchor="end" class="glabel">{escape(gname)}</text>')
        by = y
        for s, v in zip(series_names, vals):
            if v is None:
                continue
            bw = max(2.0, (v / max_val) * plot_w)
            lines.append(f'<rect x="{left_pad}" y="{by:.1f}" width="{bw:.1f}" height="{bar_h}" rx="3" fill="{COLORS[s]}"/>')
            val_text = f"{fmt.format(v)} {unit}".strip() if unit != "s" else f"{fmt.format(v)}s"
            lines.append(f'<text x="{left_pad+bw+6:.1f}" y="{by+12:.1f}" class="vlabel">{escape(val_text)}</text>')
            by += bar_h + bar_gap
        y += gh + group_gap

    lines.append("</svg>")
    out_path = os.path.join(CHARTS_DIR, out_name)
    with open(out_path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    print(f"Wrote {out_path}")

def main():
    r1 = load_json("results.json")
    r2 = load_json("results_round2.json")
    r3 = load_json("results_round3.json")
    r4 = load_json("results_round4.json")

    # 1) Round 1 classic runtime
    r1_labels = [
        ("01_primes",   "01 Primes (10M sieve)"),
        ("02_matmul",   "02 MatMul (1000x1000)"),
        ("03_sort",     "03 Sort (10M u64)"),
        ("04_wordfreq", "04 WordFreq 500M*"),
        ("05_alloc",    "05 Alloc (10M Box)"),
        ("06_parallel", "06 Parallel (2M, 4T)"),
    ]
    r1_groups = []
    for k, lbl in r1_labels:
        w = r1["workloads"][k]["results"]
        r1_groups.append((lbl, [
            w["blood"]["time_median_s"],
            w["rust"]["time_median_s"],
            w["rust_chk"]["time_median_s"],
        ]))
    render_grouped_bars(
        "runtime_round1.svg",
        "Round 1: Classic Benchmarks — Median Runtime (lower is better)",
        "Blood 0.0.28 vs Rust 1.101.0 · WSL 2 Ubuntu (i3-1115G4, 2C/4T) · 1 warmup + 10 interleaved runs · *04 uses unseeded Map vs SipHash",
        r1_groups,
        ["Blood 0.0.28", "Rust 1.101.0", "Rust (overflow-checked)"],
        unit="s",
        fmt="{:.4f}",
    )

    # 2) Round 2 real-world + idiomatic Cargo Rust overlay
    r2_groups = [
        ("07 WordFreq SipHash", [
            r2["workloads"]["07_wordfreq_secure"]["results"]["blood"]["time_median_s"],
            r2["workloads"]["07_wordfreq_secure"]["results"]["rust"]["time_median_s"],
            None,
        ]),
        ("08 CSV 2M rows", [
            r2["workloads"]["08_csv_pipeline"]["results"]["blood"]["time_median_s"],
            r2["workloads"]["08_csv_pipeline"]["results"]["rust"]["time_median_s"],
            r3["workloads"]["08_csv_vs_crate"]["results"]["rust_idio"]["time_median_s"],
        ]),
        ("09 Log 2M lines", [
            r2["workloads"]["09_log_analyzer"]["results"]["blood"]["time_median_s"],
            r2["workloads"]["09_log_analyzer"]["results"]["rust"]["time_median_s"],
            r3["workloads"]["09_log_vs_memchr"]["results"]["rust_idio"]["time_median_s"],
        ]),
        ("10 SHA-256 500 MiB", [
            r2["workloads"]["10_sha256_file"]["results"]["blood"]["time_median_s"],
            r2["workloads"]["10_sha256_file"]["results"]["rust"]["time_median_s"],
            None,
        ]),
        ("11 HTTP 5M reqs", [
            r2["workloads"]["11_http_parser"]["results"]["blood"]["time_median_s"],
            r2["workloads"]["11_http_parser"]["results"]["rust"]["time_median_s"],
            r3["workloads"]["11_http_vs_crate"]["results"]["rust_idio"]["time_median_s"],
        ]),
    ]
    render_grouped_bars(
        "runtime_round2_realworld.svg",
        "Round 2: Real-World Workloads — Blood vs Rust (lower is better)",
        "Includes idiomatic Cargo crates: csv 1.4.0 (08), memchr 2.8.4 (09), httparse 1.10.1 (11) · 1 warmup + 10 interleaved runs",
        r2_groups,
        ["Blood 0.0.28", "Rust 1.101.0", "Rust (idiomatic crate)"],
        unit="s",
        fmt="{:.4f}",
    )

    # 3) Round 3: JSON (std.Json vs serde_json) & TCP echo
    r3_groups = [
        ("12 JSON 33 MiB (250k)", [
            r3["workloads"]["12_json_roundtrip"]["results"]["blood"]["time_median_s"],
            r3["workloads"]["12_json_roundtrip"]["results"]["rust_idio"]["time_median_s"],
        ]),
        ("13 TCP Echo (40k msgs)", [
            r3["workloads"]["13_tcp_echo"]["results"]["blood"]["time_median_s"],
            r3["workloads"]["13_tcp_echo"]["results"]["rust_idio"]["time_median_s"],
        ]),
    ]
    render_grouped_bars(
        "runtime_round3_apps.svg",
        "Round 3: JSON & Loopback TCP Concurrency — Median Runtime (lower is better)",
        "Blood @derive(std.Json) vs serde_json 1.0.158 · 4-client loopback TCP echo (128 B, TCP_NODELAY) · 10 interleaved runs",
        r3_groups,
        ["Blood 0.0.28", "Rust (idiomatic crate)"],
        unit="s",
        fmt="{:.4f}",
    )

    # 4) Round 4: tightened memchr comparisons + 500 MiB streaming NDJSON
    r4_groups = [
        ("08 CSV (non-validating)", [
            r4["workloads"]["08_csv_memchr"]["results"]["blood"]["time_median_s"],
            r4["workloads"]["08_csv_memchr"]["results"]["rust_memchr"]["time_median_s"],
        ]),
        ("11 HTTP (non-validating)", [
            r4["workloads"]["11_http_memchr"]["results"]["blood"]["time_median_s"],
            r4["workloads"]["11_http_memchr"]["results"]["rust_memchr"]["time_median_s"],
        ]),
        ("14 NDJSON 500 MiB (3.87M)", [
            r4["workloads"]["14_ndjson_stream"]["results"]["blood"]["time_median_s"],
            r4["workloads"]["14_ndjson_stream"]["results"]["rust_memchr"]["time_median_s"],
        ]),
    ]
    render_grouped_bars(
        "runtime_round4_fairness.svg",
        "Round 4: Tightened memchr Parity & 500 MiB Streaming NDJSON",
        "Non-validating memchr 2.8.4 (08, 11) and streaming serde_json 1.0.158 vs @derive(std.Json) (14) · 10 interleaved runs",
        r4_groups,
        ["Blood 0.0.28", "Rust (idiomatic crate)"],
        unit="s",
        fmt="{:.4f}",
    )

    # 5) Compile time across Round 1 + Round 2
    comp_items = [
        ("01 Primes",   r1["builds"]["01_primes"]),
        ("02 MatMul",   r1["builds"]["02_matmul"]),
        ("03 Sort",     r1["builds"]["03_sort"]),
        ("04 WordFreq", r1["builds"]["04_wordfreq"]),
        ("05 Alloc",    r1["builds"]["05_alloc"]),
        ("06 Parallel", r1["builds"]["06_parallel"]),
        ("07 SecureWF", r2["builds"]["07_wordfreq_secure"]),
        ("08 CSV",      r2["builds"]["08_csv_pipeline"]),
        ("09 Log",      r2["builds"]["09_log_analyzer"]),
        ("10 SHA-256",  r2["builds"]["10_sha256_file"]),
        ("11 HTTP",     r2["builds"]["11_http_parser"]),
    ]
    c_groups = [(lbl, [b["blood"]["compile_s"], b["rust"]["compile_s"]]) for lbl, b in comp_items]
    render_grouped_bars(
        "compile_times.svg",
        "Clean Release Compile Time — Blood vs Rust (lower is better)",
        "BLOOD_CPU=native BLOOD_OBJ_CACHE=0 blood build --release --opt 3 --lto thin vs rustc -C opt-level=3 -C lto=thin -C target-cpu=native",
        c_groups,
        ["Blood 0.0.28", "Rust 1.101.0"],
        unit="s",
        fmt="{:.3f}",
    )

    # 5) Stripped binary size (KB) across all 13 workloads
    rust_r1_stripped_b = {
        "01_primes": 328920,
        "02_matmul": 353944,
        "03_sort": 333584,
        "04_wordfreq": 345600,
        "05_alloc": 329384,
        "06_parallel": 374760,
    }
    sz_groups = []
    for k, lbl in [
        ("01_primes", "01 Primes"), ("02_matmul", "02 MatMul"), ("03_sort", "03 Sort"),
        ("04_wordfreq", "04 WordFreq"), ("05_alloc", "05 Alloc"), ("06_parallel", "06 Parallel"),
    ]:
        sz_groups.append((lbl, [r1["builds"][k]["blood"]["binary_bytes"] / 1024.0, rust_r1_stripped_b[k] / 1024.0, None]))
    for k, lbl in [
        ("07_wordfreq_secure", "07 SecureWF"), ("08_csv_pipeline", "08 CSV"),
        ("09_log_analyzer", "09 Log"), ("10_sha256_file", "10 SHA-256"), ("11_http_parser", "11 HTTP"),
    ]:
        sz_groups.append((lbl, [r2["builds"][k]["blood"]["stripped_bytes"] / 1024.0, r2["builds"][k]["rust"]["stripped_bytes"] / 1024.0, None]))
    sz_groups.append(("12 JSON (serde)", [
        r3["builds"]["12_json_roundtrip"]["blood"]["stripped_bytes"] / 1024.0,
        None,
        r3["builds"]["12_json_roundtrip"]["rust_idio"]["stripped_bytes"] / 1024.0,
    ]))
    sz_groups.append(("13 TCP Echo", [
        r3["builds"]["13_tcp_echo"]["blood"]["stripped_bytes"] / 1024.0,
        None,
        r3["builds"]["13_tcp_echo"]["rust_idio"]["stripped_bytes"] / 1024.0,
    ]))
    render_grouped_bars(
        "binary_sizes_stripped.svg",
        "Stripped Release Binary Size (lower is better)",
        "Blood emits stripped ELF binaries by default; Rust binaries measured after `strip` (default rustc output is ~2.1–2.4 MB with debug_info)",
        sz_groups,
        ["Blood 0.0.28", "Rust 1.101.0", "Rust (idiomatic crate)"],
        unit="KB",
        fmt="{:.1f}",
    )

if __name__ == "__main__":
    main()
