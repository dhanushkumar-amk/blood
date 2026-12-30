# Blood Learning Lab & Blood vs Rust Benchmarks

Hands-on repo for learning **[Blood](https://github.com/anomalyco/blood)** (`v0.0.28`, early pre-alpha) with **10 beginner sample programs** (all passing `blood test`, `blood check`, and `blood lint`) plus a reproducible **Blood vs Rust benchmark suite** across 6 heavy workloads.

## Repository Structure

```text
.
├── 01_hello_world/           # Hello World
├── 02_variables_and_types/   # let, u64, i64, f64, bool, u8 char code, str
├── 03_basic_arithmetic/      # +, -, *, and safe Option<i64> division
├── 04_even_or_odd/           # if / else with modulo (%)
├── 05_print_1_to_10/         # Inclusive range loop (1..=10)
├── 06_multiplication_table/  # Formatted multiplication table
├── 07_largest_of_three/      # Comparisons with && and else if
├── 08_factorial/             # Factorial function (u64)
├── 09_reverse_string/        # UTF-8 safe reverse using chars() + Builder
├── 10_sum_and_max/           # Vec<i64> sum and Option<i64> max
├── benchmarks/               # Blood 0.0.28 vs Rust 1.101.0 suite + results.json
│   ├── blood/                # 6 Blood benchmark projects
│   ├── rust/                 # 6 matching Rust programs
│   ├── gen_data.rs           # Deterministic 500 MiB text file generator
│   ├── run_benchmarks.sh     # Automated 1 warmup + 10 interleaved run script
│   ├── results.json          # Raw recorded results from WSL 2 Ubuntu
│   └── README.md             # Full benchmark report & fairness analysis
└── README.md
```

## Quick Start (WSL Ubuntu / Linux x86-64)

### 1. Prerequisites

Blood requires **Clang 16+** and **LLD** (for `--lto thin` and linking). On Ubuntu:

```sh
sudo apt update && sudo apt install -y curl clang lld
```

*(On WSL, if you forgot your `sudo` password, run `wsl -d Ubuntu -u root -- sh -c "apt update && apt install -y clang lld"` from PowerShell.)*

### 2. Install Blood

```sh
curl -fsSL https://blood-lang.org/install.sh | sh
export PATH="$HOME/.blood/bin:$PATH"
echo 'export PATH="$HOME/.blood/bin:$PATH"' >> ~/.bashrc
blood --version
```

> Native Windows support (`x86_64-pc-windows-msvc`) is experimental and requires LLVM + Visual Studio Build Tools (C++ workload). See `docs/windows-bootstrap.md` in `anomalyco/blood`.

### 3. Run the 10 Beginner Programs

Run a single project:

```sh
cd 06_multiplication_table
blood test
blood check
blood lint
blood run
```

Or run all 10 projects in one loop:

```sh
for dir in [0-9][0-9]_*; do
  echo "=== $dir ==="
  (cd "$dir" && blood test && blood run)
done
```

Even without `clang`, you can verify tests via Blood's VM engine:

```sh
blood test --engine vm
```

**Verified status (Blood `0.0.28`):**
- `blood test --engine vm`: **10/10 passed**
- `blood check`: **10/10 passed**
- `blood lint`: **10/10 clean (`0` findings)**

## Blood vs Rust Benchmark Summary (13 Workloads + Idiomatic Crates)

Tested on **WSL 2 Ubuntu 24.04.3 LTS** (`i3-1115G4`, 2C/4T, 3.7 GiB WSL RAM) with `blood 0.0.28` and `rustc 1.101.0` — 1 warmup + 10 interleaved runs per workload, identical outputs verified byte-for-byte.

![Round 2 Real-World Workloads](benchmarks/charts/runtime_round2_realworld.svg)

![Round 3 JSON and Loopback TCP Echo](benchmarks/charts/runtime_round3_apps.svg)

### Highlights (Round 3 — Idiomatic Cargo Rust vs Blood)

| Comparison | Blood Median | Rust (Idiomatic) Median | Peak RSS (Blood / Rust) | Stripped Bin (Blood / Rust) |
|---|---:|---:|---:|---:|
| **08_csv_vs_crate** (`82 MiB`, `csv 1.4.0`)† | **0.1673 s** | 0.2632 s | 2.8 MB / 3.1 MB | **171 KB** / 375 KB |
| **09_log_vs_memchr** (`115 MiB`, `memchr 2.8.4`) | **0.1333 s** | 0.1382 s | 6.7 MB / 6.9 MB | **185 KB** / 346 KB |
| **11_http_vs_crate** (`5M` reqs, `httparse 1.10.1`)† | **0.2207 s** | 0.6166 s | 1.7 MB / 1.9 MB | **137 KB** / 335 KB |
| **12_json_roundtrip** (`33 MiB`, `serde_json 1.0.158`) | **0.0932 s** | 0.1717 s | **64.1 MB** / 84.5 MB | **222 KB** / 440 KB |
| **13_tcp_echo** (`4` clients × `10k` × `128 B`, `std::net`) | **0.2108 s** | 0.2133 s | 2.3 MB / **2.2 MB** | 477 KB / **385 KB** |

† *`csv` (RFC-4180) and `httparse` (RFC-7230) perform fuller validation than Blood's minimal delimiter scan; adding `memchr` closed almost the entire log-analyzer gap (`0.133 s` vs `0.138 s`).*

See **[`benchmarks/README.md`](benchmarks/README.md)** for **all 13 workloads** (Rounds 1, 2, and 3), all 5 SVG charts, compile times, min/max, stripped vs unstripped binary sizes, exact flags, and honest fairness notes.

To reproduce:

```sh
bash benchmarks/run_benchmarks.sh                  # Rounds 1 & 2
python3 benchmarks/generate_charts.py              # regenerate SVG charts
```

## Real-World Takeaway

- **Blood shines for** fast iteration (4×–20× faster builds in these tests), ergonomic testing (`needs`/`fails`/`provide` with no lifetime annotations), and competitive native performance.
- **Rust still wins today** for production systems, ecosystem maturity (`crates.io`), stability (Blood is pre-alpha with no backward compatibility before 1.0), security defaults (`SipHash` by default), and native Windows support.
