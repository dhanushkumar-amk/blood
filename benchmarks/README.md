# Blood vs Rust Benchmarks

Matching implementations of 6 large workloads in **Blood `0.0.28`** and **Rust `1.101.0`**, run on the **same OS** (WSL 2 Ubuntu 24.04.3 LTS) with **interleaved execution** (1 warmup + 10 timed runs per binary, rotating `blood → rust → rust_chk` each iteration).

Raw JSON data from the recorded run lives in [`results.json`](results.json).

## Contents

```text
benchmarks/
├── blood/
│   ├── 01_primes/       # Sieve of Eratosthenes up to 10M
│   ├── 02_matmul/       # 1000 x 1000 f64 matrix multiply (i-k-j order)
│   ├── 03_sort/         # Sort 10M SplitMix64 u64 values (sort_unstable)
│   ├── 04_wordfreq/     # Streaming 1 MiB chunked word frequency on 500 MiB file
│   ├── 05_alloc/        # 10M Box<Node> alloc/free through a 1024-slot ring
│   └── 06_parallel/     # Parallel trial-division prime count up to 2M (4 threads)
├── rust/
│   ├── 01_primes.rs
│   ├── 02_matmul.rs
│   ├── 03_sort.rs
│   ├── 04_wordfreq.rs
│   ├── 05_alloc.rs
│   └── 06_parallel.rs
├── gen_data.rs          # Deterministic 500 MiB ASCII text generator
├── run_benchmarks.sh    # Full reproducible runner (writes data/bin to ~/blood-vs-rust-bench-run)
└── results.json         # Raw recorded timings, peak RSS, compile times, binary sizes
```

## How to Reproduce

Run inside WSL Ubuntu (or Linux x86-64 with `blood`, `clang`, `lld`, `rustc`, `python3`, and `/usr/bin/time`):

```sh
bash benchmarks/run_benchmarks.sh
```

The script puts the generated **500 MiB** dataset and compiled binaries under `~/blood-vs-rust-bench-run` by default (keeping the repo lightweight). You can override:

```sh
WORK_DIR=/tmp/my-bench RUNS=10 WARMUP=1 bash benchmarks/run_benchmarks.sh
```

## Recorded Environment

| Item | Value |
|---|---|
| **Host OS** | Microsoft Windows 11 Home Single Language (Build 26300, x86-64) |
| **Benchmark OS** | Ubuntu 24.04.3 LTS (WSL 2, Linux `6.6.87.2-microsoft-standard-WSL2 x86_64`) |
| **CPU** | 11th Gen Intel Core i3-1115G4 @ 3.00 GHz (2 physical cores / 4 threads) |
| **RAM** | Host: 7.65 GB · WSL: 3.7 GiB total (3.3 GiB available), 1.0 GiB swap |
| **Blood** | `blood 0.0.28 (#de7e0ab5, store vintage #b6a0044a)` |
| **Clang / LLD** | `Ubuntu clang version 18.1.3 (1ubuntu1)`, `Ubuntu LLD 18.1.3` |
| **Rust** | `rustc 1.101.0 (4fe83d837 2026-12-22)` (`stable-x86_64-unknown-linux-gnu`) |
| **Dataset** | `words_500m.txt` — `524,288,000` bytes (500 MiB), `65,764,287` words, 5,000-word Zipf-skewed ASCII vocabulary |

## Exact Build Commands

```sh
# Blood (optimized release, native CPU, object cache disabled)
BLOOD_CPU=native BLOOD_OBJ_CACHE=0 blood build --release --opt 3 --lto thin -o "$OUT" --no-color

# Rust standard release
rustc -C opt-level=3 -C lto=thin -C target-cpu=native "$SRC" -o "$OUT"

# Rust overflow-checked release (matches Blood's default trapping integer arithmetic)
rustc -C opt-level=3 -C lto=thin -C target-cpu=native -C overflow-checks=yes "$SRC" -o "$OUT"
```

## Runtime & Peak Memory Results (1 warmup + 10 interleaved runs)

All three binaries produced **identical output** on every workload.

| Workload (Input) | Verified Output | Config | Median | Min | Max | Peak RSS (Med) |
|---|---|---|---:|---:|---:|---:|
| **01_primes** (`10,000,000`) | `664579` | Blood | 0.1783 s | 0.0831 s | 0.2170 s | 11,520 KB |
| | | Rust | 0.1983 s | **0.0756 s** | 0.3153 s | 11,648 KB |
| | | Rust (`chk`) | **0.1723 s** | 0.0844 s | 0.2633 s | 11,648 KB |
| **02_matmul** (`1000 × 1000` `f64`, i-k-j) | `24634170.000000` | Blood | 0.7543 s | 0.6416 s | 1.2681 s | 25,088 KB |
| | | Rust | **0.7046 s** | 0.5895 s | 1.4108 s | 25,344 KB |
| | | Rust (`chk`) | 0.7322 s | **0.5846 s** | 1.5531 s | 25,280 KB |
| **03_sort** (`10,000,000` `u64`, SplitMix64) | `1486004538222 9223770849619137476 18446743351437188340 ok` | Blood | **0.2619 s** | **0.2411 s** | 0.3249 s | 79,744 KB |
| | | Rust | 0.3424 s | 0.3193 s | 0.6486 s | 80,128 KB |
| | | Rust (`chk`) | 0.3925 s | 0.3296 s | 0.8047 s | 80,128 KB |
| **04_wordfreq** (`500 MiB`, 1 MiB stream) | `65764287 5000 kivihuv 456614` | Blood\* | **2.1183 s** | **1.5193 s** | 2.7308 s | 3,200 KB |
| | | Rust\* | 3.0981 s | 1.9166 s | 3.3788 s | 3,712 KB |
| | | Rust (`chk`)\* | 3.1026 s | 1.9820 s | 3.4910 s | 3,712 KB |
| **05_alloc** (`10,000,000` `Box<Node>`) | `99989821568256` | Blood | 0.1480 s | **0.0876 s** | 0.1934 s | 1,792 KB |
| | | Rust | 0.1434 s | 0.1169 s | 0.2125 s | 2,176 KB |
| | | Rust (`chk`) | **0.1310 s** | 0.0990 s | 0.2212 s | 2,048 KB |
| **06_parallel** (`2,000,000`, 4 threads) | `148933` | Blood | 0.0739 s | 0.0732 s | 0.0757 s | 2,304 KB |
| | | Rust | 0.0738 s | **0.0726 s** | 0.0759 s | 2,176 KB |
| | | Rust (`chk`) | **0.0737 s** | 0.0728 s | 0.0743 s | 2,176 KB |

\* *Hasher mismatch — see Fairness Notes below.*

## Compile Time & Binary Size

| Workload | Blood Compile | Rust Compile | Rust (`chk`) Compile | Blood Bin (stripped) | Rust Bin (unstripped) | Rust Bin (stripped) |
|---|---:|---:|---:|---:|---:|---:|
| **01_primes** | **0.860 s** | 3.757 s | 5.359 s | **132,472 B** | 2,127,344 B | 328,920 B |
| **02_matmul** | **0.253 s** | 5.146 s | 4.026 s | **141,560 B** | 2,228,728 B | 353,944 B |
| **03_sort** | **0.423 s** | 4.543 s | 5.113 s | **164,280 B** | 2,133,024 B | 333,584 B |
| **04_wordfreq** | **0.296 s** | 4.833 s | 3.595 s | **151,856 B** | 2,181,344 B | 345,600 B |
| **05_alloc** | **0.257 s** | 3.384 s | 4.393 s | **137,456 B** | 2,128,176 B | 329,384 B |
| **06_parallel** | **0.643 s** | 4.766 s | 4.921 s | 464,016 B | 2,434,336 B | **374,760 B** |

## Honest Analysis & Fairness Notes

- **Where Rust wins:** `02_matmul` (~7% faster median), best `min` on `01_primes` (`0.0756 s` vs `0.0831 s`), stripped binary size with multithreading (`06_parallel`: `375 KB` vs `464 KB`), and HashDoS-safe defaults.
- **Where Blood wins:** compile speed (**4×–20× faster**), `03_sort` (~24% faster median with lower variance), single-threaded stripped binary size (~2.0×–2.5× smaller), and slightly lower peak RSS on 5 of 6 workloads (~128–512 KB).
- **Dead ties:** `06_parallel` (`0.0737–0.0739 s`) and `05_alloc` (`0.1310–0.1480 s`).
- **Not strictly apples-to-apples:**
  1. **`04_wordfreq` hasher difference:** Blood's `std.Map` uses a fast unseeded hash (`swar_mix`, **not HashDoS-safe**). Rust's `HashMap` defaults to keyed **SipHash-1-3**. A fair DoS-safe test would use Blood's `std.SecureMap` (or Rust's `FxHashMap`/`ahash` for trusted keys).
  2. **Default binary stripping:** `blood build --release` emits **stripped** ELF binaries; `rustc` emits **unstripped binaries with `debug_info`** by default. Both unstripped and stripped Rust sizes are listed above.
  3. **Overflow checks:** Blood keeps overflow checks on in release builds unless `@overflow(wrap)` is applied; `rust_chk` (`-C overflow-checks=yes`) equalizes this.
  4. **Compile cache:** Blood's `~/.cache/blood` project store was already initialized from small-input verification (even with `BLOOD_OBJ_CACHE=0`), while `rustc` compiled from scratch with ThinLTO every time.
  5. **Sort internals:** Both called standard `sort_unstable()`, comparing standard-library sort implementations.
  6. **Laptop jitter:** On a 2C/4T laptop inside WSL 2, short sub-second runs showed normal turbo/background variance; interleaving reduced bias.
