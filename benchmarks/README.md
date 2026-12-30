# Blood vs Rust Benchmarks (11 Workloads)

Matching zero-dependency implementations in **Blood `0.0.28`** and **Rust `1.101.0`**, run on the **same OS** (WSL 2 Ubuntu 24.04.3 LTS) with **interleaved execution** (1 warmup + 10 timed runs per binary, rotating `blood → rust → rust_chk` each iteration).

- **Round 1 (`01..06`):** Classic compute, sorting, memory, allocation, and multi-core workloads — raw data in [`results.json`](results.json).
- **Round 2 (`07..11`):** Real-world application workloads (SipHash-safe word frequency, CSV ETL pipeline, log analyzer with percentiles, streaming SHA-256, HTTP/1.1 parser) — raw data in [`results_round2.json`](results_round2.json).

## Contents

```text
benchmarks/
├── blood/
│   ├── 01_primes/           # Sieve of Eratosthenes up to 10M
│   ├── 02_matmul/           # 1000 x 1000 f64 matrix multiply (i-k-j order)
│   ├── 03_sort/             # Sort 10M SplitMix64 u64 values (sort_unstable)
│   ├── 04_wordfreq/         # 500 MiB word frequency (Blood std.Map vs Rust HashMap)
│   ├── 05_alloc/            # 10M Box<Node> alloc/free through a 1024-slot ring
│   ├── 06_parallel/         # Parallel trial-division prime count up to 2M (4 threads)
│   ├── 07_wordfreq_secure/  # 500 MiB word frequency (Blood std.SecureMap vs Rust HashMap — SipHash!)
│   ├── 08_csv_pipeline/     # 82 MiB / 2M-row CSV filter, group-by, aggregate, sort
│   ├── 09_log_analyzer/     # 115 MiB / 2M-line access log grep + status + p50/p95/p99
│   ├── 10_sha256_file/      # 500 MiB streaming pure SHA-256 (verified vs sha256sum)
│   └── 11_http_parser/      # 5M raw HTTP/1.1 request parses in memory
├── rust/                    # Matching 01..11 Rust implementations
├── gen_data.rs              # Deterministic 500 MiB ASCII text generator
├── gen_real_data.rs         # Deterministic 2M-row CSV + 2M-line access log generator
├── run_benchmarks.sh        # Automated runner (SUITE=all|round1|round2)
├── results.json             # Round 1 raw JSON
└── results_round2.json      # Round 2 raw JSON
```

## How to Reproduce

Run inside WSL Ubuntu (or Linux x86-64 with `blood`, `clang`, `lld`, `rustc`, `python3`, and `/usr/bin/time`):

```sh
bash benchmarks/run_benchmarks.sh                  # all 11 benchmarks
SUITE=round2 bash benchmarks/run_benchmarks.sh     # real-world suite only
```

All generated datasets and compiled binaries live under `~/blood-vs-rust-bench-run` by default (override with `WORK_DIR=...`, `RUNS=...`, `WARMUP=...`).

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
| **Datasets** | `words_500m.txt` (`524,288,000` B, `65,764,287` words) · `orders_2m.csv` (`82 MiB`, `2,000,000` rows) · `access_2m.log` (`115 MiB`, `2,000,000` lines) |

## Exact Build Commands

```sh
# Blood (optimized release, native CPU, object cache disabled)
BLOOD_CPU=native BLOOD_OBJ_CACHE=0 blood build --release --opt 3 --lto thin -o "$OUT" --no-color

# Rust standard release
rustc -C opt-level=3 -C lto=thin -C target-cpu=native "$SRC" -o "$OUT"

# Rust overflow-checked release (matches Blood's default trapping integer arithmetic)
rustc -C opt-level=3 -C lto=thin -C target-cpu=native -C overflow-checks=yes "$SRC" -o "$OUT"
```

---

## Round 1 — Classic Compute, Memory & Parallelism

| Workload | Verified Output | Config | Median | Min | Max | Peak RSS (Med) |
|---|---|---|---:|---:|---:|---:|
| **01_primes** (`10M`) | `664579` | Blood | 0.1783 s | 0.0831 s | 0.2170 s | 11,520 KB |
| | | Rust | 0.1983 s | **0.0756 s** | 0.3153 s | 11,648 KB |
| | | Rust (`chk`) | **0.1723 s** | 0.0844 s | 0.2633 s | 11,648 KB |
| **02_matmul** (`1000×1000` `f64`) | `24634170.000000` | Blood | 0.7543 s | 0.6416 s | 1.2681 s | 25,088 KB |
| | | Rust | **0.7046 s** | 0.5895 s | 1.4108 s | 25,344 KB |
| | | Rust (`chk`) | 0.7322 s | **0.5846 s** | 1.5531 s | 25,280 KB |
| **03_sort** (`10M` `u64`) | `1486004538222 ... ok` | Blood | **0.2619 s** | **0.2411 s** | 0.3249 s | 79,744 KB |
| | | Rust | 0.3424 s | 0.3193 s | 0.6486 s | 80,128 KB |
| | | Rust (`chk`) | 0.3925 s | 0.3296 s | 0.8047 s | 80,128 KB |
| **04_wordfreq** (`500 MiB`)\* | `65764287 5000 kivihuv 456614` | Blood\* | **2.1183 s** | **1.5193 s** | 2.7308 s | 3,200 KB |
| | | Rust\* | 3.0981 s | 1.9166 s | 3.3788 s | 3,712 KB |
| | | Rust (`chk`)\* | 3.1026 s | 1.9820 s | 3.4910 s | 3,712 KB |
| **05_alloc** (`10M` `Box<Node>`) | `99989821568256` | Blood | 0.1480 s | **0.0876 s** | 0.1934 s | 1,792 KB |
| | | Rust | 0.1434 s | 0.1169 s | 0.2125 s | 2,176 KB |
| | | Rust (`chk`) | **0.1310 s** | 0.0990 s | 0.2212 s | 2,048 KB |
| **06_parallel** (`2M`, 4 threads) | `148933` | Blood | 0.0739 s | 0.0732 s | 0.0757 s | 2,304 KB |
| | | Rust | 0.0738 s | **0.0726 s** | 0.0759 s | 2,176 KB |
| | | Rust (`chk`) | **0.0737 s** | 0.0728 s | 0.0743 s | 2,176 KB |

---

## Round 2 — Real-World Application Workloads

| Workload | Verified Output | Config | Median | Min | Max | Peak RSS (Med) |
|---|---|---|---:|---:|---:|---:|
| **07_wordfreq_secure** (`500 MiB`, SipHash vs SipHash) | `65764287 5000 kivihuv 456614` | Blood | **2.1886 s** | **1.8065 s** | 2.9502 s | 3,200 KB |
| | | Rust | 2.3574 s | 2.0745 s | 4.0489 s | 3,712 KB |
| | | Rust (`chk`) | 2.8562 s | 2.1656 s | 3.5798 s | 3,712 KB |
| **08_csv_pipeline** (`82 MiB`, 2M rows)† | `1250000 156294175440 15 eu-central\|food ...` | Blood† | **0.1871 s** | **0.1196 s** | 0.2715 s | 2,688 KB |
| | | Rust† | 0.2044 s | 0.1779 s | 0.4208 s | 3,072 KB |
| | | Rust (`chk`)† | 0.2620 s | 0.2118 s | 0.3610 s | 3,072 KB |
| **09_log_analyzer** (`115 MiB`, 2M lines)† | `2000000 922629 615515 461856 500000 139 1581 1915` | Blood† | **0.1215 s** | **0.0872 s** | 0.2159 s | 6,656 KB |
| | | Rust† | 0.2292 s | 0.1719 s | 0.3560 s | 6,912 KB |
| | | Rust (`chk`)† | 0.2523 s | 0.1645 s | 0.3810 s | 6,912 KB |
| **10_sha256_file** (`500 MiB`, pure SHA-256) | `58a26e66d0193eaef5726140e1b012243e016df531a04cfb99abd30256e455b6`‡ | Blood | 3.4623 s | 3.0231 s | 5.0857 s | 1,792 KB |
| | | Rust | 3.3966 s | 2.6881 s | 4.4817 s | 2,048 KB |
| | | Rust (`chk`) | **3.3271 s** | **2.4218 s** | 4.3591 s | 2,048 KB |
| **11_http_parser** (`5M` requests)† | `2500000 2500000 20000000 67500000` | Blood† | **0.2395 s** | **0.1840 s** | 0.3032 s | 1,664 KB |
| | | Rust† | 0.6697 s | 0.4505 s | 1.0205 s | 1,920 KB |
| | | Rust (`chk`)† | 0.7430 s | 0.4498 s | 1.3257 s | 1,920 KB |

\* *`04_wordfreq` used Blood's unseeded `std.Map` (`swar_mix`) vs Rust's SipHash `HashMap`. `07_wordfreq_secure` fixes this with Blood's SipHash `std.SecureMap`.*
† *`08`/`09`/`11` highlight a real-world **stdlib vs zero-dep** difference — see Fairness Notes below.*
‡ *Also verified identical to Linux `sha256sum` on both `words_5m.txt` and `words_500m.txt`.*

---

## Compile Time & Binary Size (All 11 Benchmarks)

| Workload | Blood Compile | Rust Compile | Rust (`chk`) Compile | Blood Bin (stripped) | Rust Bin (unstripped) | Rust Bin (stripped) |
|---|---:|---:|---:|---:|---:|---:|
| **01_primes** | **0.860 s** | 3.757 s | 5.359 s | **132,472 B** | 2,127,344 B | 328,920 B |
| **02_matmul** | **0.253 s** | 5.146 s | 4.026 s | **141,560 B** | 2,228,728 B | 353,944 B |
| **03_sort** | **0.423 s** | 4.543 s | 5.113 s | **164,280 B** | 2,133,024 B | 333,584 B |
| **04_wordfreq** | **0.296 s** | 4.833 s | 3.595 s | **151,856 B** | 2,181,344 B | 345,600 B |
| **05_alloc** | **0.257 s** | 3.384 s | 4.393 s | **137,456 B** | 2,128,176 B | 329,384 B |
| **06_parallel** | **0.643 s** | 4.766 s | 4.921 s | 464,016 B | 2,434,336 B | **374,760 B** |
| **07_wordfreq_secure** | **0.471 s** | 3.954 s | 3.084 s | **155,128 B** | 2,181,488 B | 345,600 B |
| **08_csv_pipeline** | **0.276 s** | 4.016 s | 3.801 s | **171,384 B** | 2,200,664 B | 360,048 B |
| **09_log_analyzer** | **0.303 s** | 3.979 s | 3.901 s | **185,296 B** | 2,147,784 B | 338,304 B |
| **10_sha256_file** | **0.289 s** | 3.920 s | 4.312 s | **140,432 B** | 2,142,960 B | 334,192 B |
| **11_http_parser** | **0.258 s** | 3.266 s | 3.085 s | **136,504 B** | 2,128,216 B | 329,752 B |

---

## Honest Analysis & Fairness Notes

### What changed after Round 2 (real-world tests)?
- **Blood won the fair SipHash test too (`07_wordfreq_secure`):** Switching Blood from `std.Map` to `std.SecureMap` (keyed SipHash) still beat Rust's default `HashMap` by **~7%** median (`2.19s` vs `2.36s`) with ~500 KB less peak RSS (`3.2 MB` vs `3.7 MB`).
- **Rust won pure compute/crypto (`10_sha256_file`) and matrix math (`02_matmul`):** On identical pure-code SHA-256 over 500 MiB, Rust was ~2–4% faster on median (`3.33–3.40s` vs `3.46s`) and ~11–20% faster on `min` (`2.42–2.69s` vs `3.02s`).
- **Blood crushed zero-dependency text/byte scanning (`08`, `09`, `11`) — here's the honest catch:** Blood ships SIMD byte/substring search right in its standard library (`std.bytes.find_byte`, `std.bytes.find`). Rust's `std` does **not** include a byte `memchr`/SIMD finder — real Rust projects pull the **`memchr` crate** (or `httparse` / `csv`) from `crates.io`. So `11_http_parser` (`0.24s` vs `0.67s`) reflects **Blood's batteries-included SIMD `std`** vs **zero-dependency Rust**, *not* a fundamental LLVM/Rust speed limit.

### Other fairness notes
1. **Default binary stripping:** `blood build --release` emits **stripped** ELF binaries; `rustc` defaults to **unstripped with `debug_info`**. Stripped Rust sizes (`329–375 KB`) are included above alongside default unstripped sizes (`2.1–2.4 MB`).
2. **Overflow checks:** Blood keeps overflow checks on in release builds unless `@overflow(wrap)` is applied; `rust_chk` (`-C overflow-checks=yes`) equalizes this.
3. **Compile cache:** Blood's `~/.cache/blood` project store was already initialized before clean rebuilds (even with `BLOOD_OBJ_CACHE=0`), while `rustc` ran a full ThinLTO compile every time.
4. **CSV dataset LCG note:** `gen_real_data.rs` generated `(nxt() % 6)` and `(nxt() % 8)` from an LCG, yielding `15` unique `(region, category)` groups instead of `48`; both Blood and Rust processed the exact same file and matched identically.
5. **Laptop jitter:** On a 2C/4T laptop under WSL 2, short sub-second runs fluctuate with turbo/background activity; interleaved execution minimized bias.
6. **Production reality:** Even with impressive speed and smaller builds, Blood is still early pre-alpha (`0.0.28`, no backward compatibility before 1.0, experimental Windows support, small ecosystem). Rust remains far safer for production software today.
