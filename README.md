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

## Blood vs Rust Benchmark Summary (11 Workloads)

Tested on **WSL 2 Ubuntu 24.04.3 LTS** (`i3-1115G4`, 2C/4T, 3.7 GiB WSL RAM) with `blood 0.0.28` and `rustc 1.101.0` — 1 warmup + 10 interleaved runs per workload, identical outputs verified byte-for-byte.

### Round 1 — Classic Compute, Memory & Parallelism

| Workload | Blood Median | Rust Median | Rust (`chk`) Median | Peak RSS (Blood / Rust) | Compile (Blood / Rust) |
|---|---:|---:|---:|---:|---:|
| **01_primes** (`10M` sieve) | 0.1783 s | 0.1983 s | **0.1723 s** | 11.5 MB / 11.6 MB | **0.860 s** / 3.757 s |
| **02_matmul** (`1000×1000` `f64`) | 0.7543 s | **0.7046 s** | 0.7322 s | 25.1 MB / 25.3 MB | **0.253 s** / 5.146 s |
| **03_sort** (`10M` `u64`) | **0.2619 s** | 0.3424 s | 0.3925 s | 79.7 MB / 80.1 MB | **0.423 s** / 4.543 s |
| **04_wordfreq** (`500 MiB`)\* | **2.1183 s** | 3.0981 s | 3.1026 s | 3.2 MB / 3.7 MB | **0.296 s** / 4.833 s |
| **05_alloc** (`10M` `Box<Node>`) | 0.1480 s | 0.1434 s | **0.1310 s** | 1.8 MB / 2.2 MB | **0.257 s** / 3.384 s |
| **06_parallel** (`2M`, 4 threads) | 0.0739 s | 0.0738 s | **0.0737 s** | 2.3 MB / 2.2 MB | **0.643 s** / 4.766 s |

### Round 2 — Real-World Application Workloads

| Workload | Blood Median | Rust Median | Rust (`chk`) Median | Peak RSS (Blood / Rust) | Compile (Blood / Rust) |
|---|---:|---:|---:|---:|---:|
| **07_wordfreq_secure** (`500 MiB`, SipHash vs SipHash) | **2.1886 s** | 2.3574 s | 2.8562 s | 3.2 MB / 3.7 MB | **0.471 s** / 3.954 s |
| **08_csv_pipeline** (`82 MiB`, 2M rows)† | **0.1871 s** | 0.2044 s | 0.2620 s | 2.7 MB / 3.1 MB | **0.276 s** / 4.016 s |
| **09_log_analyzer** (`115 MiB`, 2M lines)† | **0.1215 s** | 0.2292 s | 0.2523 s | 6.7 MB / 6.9 MB | **0.303 s** / 3.979 s |
| **10_sha256_file** (`500 MiB`, pure SHA-256) | 3.4623 s | 3.3966 s | **3.3271 s** | 1.8 MB / 2.0 MB | **0.289 s** / 3.920 s |
| **11_http_parser** (`5M` requests)† | **0.2395 s** | 0.6697 s | 0.7430 s | 1.7 MB / 1.9 MB | **0.258 s** / 3.266 s |

\* *`04_wordfreq` used unseeded `std.Map` vs SipHash `HashMap`; `07_wordfreq_secure` compares SipHash vs SipHash directly.*
† *Blood ships SIMD `std.bytes.find_byte`/`find` in `std`; real Rust apps normally add the `memchr`/`httparse`/`csv` crates rather than hand-written byte loops.*

See **[`benchmarks/README.md`](benchmarks/README.md)** for full min/max timings, stripped vs unstripped binary sizes, exact compiler flags, and fairness notes.

To re-run the benchmarks yourself (requires `rustc` in WSL/Linux):

```sh
bash benchmarks/run_benchmarks.sh                  # all 11 benchmarks
SUITE=round2 bash benchmarks/run_benchmarks.sh     # real-world suite only
```

## Real-World Takeaway

- **Blood shines for** fast iteration (4×–20× faster builds in these tests), ergonomic testing (`needs`/`fails`/`provide` with no lifetime annotations), and competitive native performance.
- **Rust still wins today** for production systems, ecosystem maturity (`crates.io`), stability (Blood is pre-alpha with no backward compatibility before 1.0), security defaults (`SipHash` by default), and native Windows support.
