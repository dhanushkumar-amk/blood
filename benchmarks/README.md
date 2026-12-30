# Blood vs Rust Benchmarks (14 Workloads + Idiomatic Rust Crates)

Matching implementations in **Blood `0.0.28`** and **Rust `1.101.0`**, run on the **same OS** (WSL 2 Ubuntu 24.04.3 LTS) with **interleaved execution** (1 warmup + 10 timed runs per binary, rotating execution order each iteration). Every comparison verified **byte-for-byte identical output**.

- **Round 1 (`01..06`):** Classic compute, sorting, memory, allocation, and multi-core workloads — [`results.json`](results.json)
- **Round 2 (`07..11`):** Real-world workloads (SipHash word frequency, CSV ETL, log analyzer, SHA-256, HTTP/1.1 parser) — [`results_round2.json`](results_round2.json)
- **Round 3 (`08/09/11` crates + `12` JSON + `13` TCP):** Idiomatic Cargo Rust (`csv`, `memchr`, `httparse`, `serde_json`), Blood `@derive(std.Json)`, and 4-client loopback TCP echo — [`results_round3.json`](results_round3.json)
- **Round 4 (`08/11` `memchr` parity + `14` 500 MiB NDJSON):** Tightened apples-to-apples non-validating `memchr` comparisons and **500 MiB / 3.87M-record streaming NDJSON** — [`results_round4.json`](results_round4.json)

![Round 4 Fairness and 500 MiB NDJSON](charts/runtime_round4_fairness.svg)

![Round 2 Real-World Workloads](charts/runtime_round2_realworld.svg)

![Round 3 JSON and Loopback TCP Echo](charts/runtime_round3_apps.svg)

![Round 1 Classic Benchmarks](charts/runtime_round1.svg)

![Clean Release Compile Times](charts/compile_times.svg)

![Stripped Release Binary Sizes](charts/binary_sizes_stripped.svg)

## Contents

```text
benchmarks/
├── blood/                   # 13 standalone Blood projects (01..13)
├── rust/                    # 11 zero-dependency Rust programs (01..11)
├── rust_idiomatic/          # Cargo project: csv, memchr, httparse, serde_json, TCP echo
├── charts/                  # 5 crisp GitHub-ready SVG charts (generated from JSON)
├── gen_data.rs              # Deterministic 500 MiB ASCII text generator
├── gen_real_data.rs         # Deterministic 2M-row CSV + 2M-line access log generator
├── gen_json.rs              # Deterministic 33 MiB / 250k-record JSON array generator
├── generate_charts.py       # Zero-dependency SVG chart generator
├── run_benchmarks.sh        # Automated runner for Round 1 & Round 2
├── results.json             # Round 1 raw JSON
├── results_round2.json      # Round 2 raw JSON
└── results_round3.json      # Round 3 raw JSON (idiomatic crates + JSON + TCP echo)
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
| **Rust crates** | `csv 1.4.0`, `httparse 1.10.1`, `memchr 2.8.4`, `serde 1.0.230`, `serde_json 1.0.158` |
| **Datasets** | `words_500m.txt` (`500 MiB`, `65.76M` words) · `orders_2m.csv` (`82 MiB`, `2M` rows) · `access_2m.log` (`115 MiB`, `2M` lines) · `users_50m.json` (`33 MiB`, `250k` records) |

## Exact Build Commands

```sh
# Blood (optimized release, native CPU, object cache disabled)
BLOOD_CPU=native BLOOD_OBJ_CACHE=0 blood build --release --opt 3 --lto thin -o "$OUT" --no-color

# Rust zero-dep standard release
rustc -C opt-level=3 -C lto=thin -C target-cpu=native "$SRC" -o "$OUT"

# Rust zero-dep overflow-checked release (matches Blood's default trapping integer arithmetic)
rustc -C opt-level=3 -C lto=thin -C target-cpu=native -C overflow-checks=yes "$SRC" -o "$OUT"

# Rust idiomatic Cargo release (csv, memchr, httparse, serde_json, TCP echo)
RUSTFLAGS="-C target-cpu=native" cargo build --release --manifest-path benchmarks/rust_idiomatic/Cargo.toml

# Regenerate charts from JSON
python3 benchmarks/generate_charts.py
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

## Round 2 — Real-World Application Workloads (Zero-Dependency Rust)

| Workload | Verified Output | Config | Median | Min | Max | Peak RSS (Med) |
|---|---|---|---:|---:|---:|---:|
| **07_wordfreq_secure** (`500 MiB`, SipHash) | `65764287 5000 kivihuv 456614` | Blood | **2.1886 s** | **1.8065 s** | 2.9502 s | 3,200 KB |
| | | Rust | 2.3574 s | 2.0745 s | 4.0489 s | 3,712 KB |
| | | Rust (`chk`) | 2.8562 s | 2.1656 s | 3.5798 s | 3,712 KB |
| **08_csv_pipeline** (`82 MiB`, 2M rows) | `1250000 156294175440 15 eu-central\|food ...` | Blood | **0.1871 s** | **0.1196 s** | 0.2715 s | 2,688 KB |
| | | Rust | 0.2044 s | 0.1779 s | 0.4208 s | 3,072 KB |
| | | Rust (`chk`) | 0.2620 s | 0.2118 s | 0.3610 s | 3,072 KB |
| **09_log_analyzer** (`115 MiB`, 2M lines) | `2000000 922629 615515 461856 500000 139 1581 1915` | Blood | **0.1215 s** | **0.0872 s** | 0.2159 s | 6,656 KB |
| | | Rust | 0.2292 s | 0.1719 s | 0.3560 s | 6,912 KB |
| | | Rust (`chk`) | 0.2523 s | 0.1645 s | 0.3810 s | 6,912 KB |
| **10_sha256_file** (`500 MiB`, pure SHA-256) | `58a26e66...55b6`‡ | Blood | 3.4623 s | 3.0231 s | 5.0857 s | 1,792 KB |
| | | Rust | 3.3966 s | 2.6881 s | 4.4817 s | 2,048 KB |
| | | Rust (`chk`) | **3.3271 s** | **2.4218 s** | 4.3591 s | 2,048 KB |
| **11_http_parser** (`5M` requests) | `2500000 2500000 20000000 67500000` | Blood | **0.2395 s** | **0.1840 s** | 0.3032 s | 1,664 KB |
| | | Rust | 0.6697 s | 0.4505 s | 1.0205 s | 1,920 KB |
| | | Rust (`chk`) | 0.7430 s | 0.4498 s | 1.3257 s | 1,920 KB |

---

## Round 3 — Blood vs Idiomatic Cargo Rust (`csv`, `memchr`, `httparse`, `serde_json`, TCP Echo)

Fresh head-to-head interleaved runs (1 warmup + 10 timed runs):

| Comparison | Rust Crate | Config | Median | Min | Max | Peak RSS (Med) | Bin (Stripped) |
|---|---|---|---:|---:|---:|---:|---:|
| **08_csv_vs_crate** (`82 MiB`, 2M rows) | `csv 1.4.0` | Blood | **0.1673 s** | **0.1409 s** | 0.3708 s | 2,752 KB | **171 KB** |
| | | Rust (`csv`) | 0.2632 s | 0.2320 s | 0.6820 s | 3,072 KB | 375 KB |
| **09_log_vs_memchr** (`115 MiB`, 2M lines) | `memchr 2.8.4` | Blood | **0.1333 s** | **0.1085 s** | 0.1657 s | 6,656 KB | **185 KB** |
| | | Rust (`memchr`) | 0.1382 s | 0.1109 s | 0.1633 s | 6,912 KB | 346 KB |
| **11_http_vs_crate** (`5M` requests) | `httparse 1.10.1` | Blood | **0.2207 s** | **0.1909 s** | 0.2978 s | 1,664 KB | **137 KB** |
| | | Rust (`httparse`) | 0.6166 s | 0.4907 s | 0.8194 s | 1,920 KB | 335 KB |
| **12_json_roundtrip** (`33 MiB`, `250k` records) | `serde_json 1.0.158` | Blood | **0.0932 s** | **0.0640 s** | 0.1594 s | **64,128 KB** | **222 KB** |
| | | Rust (`serde_json`) | 0.1717 s | 0.1447 s | 0.2352 s | 84,480 KB | 440 KB |
| **13_tcp_echo** (`4` clients × `10k` × `128 B`) | `std::net` | Blood (`BLOOD_THREADS=8`) | **0.2108 s** | **0.1615 s** | 0.3257 s | 2,304 KB | 477 KB |
| | | Rust (`std::net`) | 0.2133 s | 0.1705 s | 0.3185 s | **2,176 KB** | **385 KB** |

Verified outputs:
- `12_json_roundtrip`: `{"total":250000,"active_count":187500,"admin_count":41814,"active_balance_cents":375605946020,"top_ids":[35408,203893,90759,226593,161867]}`
- `13_tcp_echo`: `40000 5120000`

---

## Round 4 — Tightened `memchr` Parity & 500 MiB Streaming NDJSON

Fresh head-to-head interleaved runs (1 warmup + 10 timed runs):

| Comparison | Rust Crate | Config | Median | Min | Max | Peak RSS (Med) |
|---|---|---|---:|---:|---:|---:|
| **08_csv_memchr** (`82 MiB`, non-validating) | `memchr 2.8.4` | Blood | **0.1335 s** | **0.1223 s** | 0.1961 s | 2,816 KB |
| | | Rust (`memchr`) | 0.1568 s | 0.1392 s | 0.2908 s | 3,072 KB |
| **11_http_memchr** (`5M` reqs, non-validating) | `memchr 2.8.4` | Blood | **0.1754 s** | **0.1652 s** | 0.4569 s | 1,664 KB |
| | | Rust (`memchr`) | 0.2598 s | 0.2111 s | 0.5648 s | 1,920 KB |
| **14_ndjson_stream** (`500 MiB`, `3,871,262` records) | `serde_json 1.0.158` | Blood | **0.6250 s** | **0.4229 s** | 0.9171 s | **2,816 KB** |
| | | Rust (`serde_json`) | 1.9758 s | 1.6293 s | 3.0746 s | 3,072 KB |

Verified `14_ndjson_stream` output:
`{"total":3871262,"active_count":2903446,"admin_count":645864,"active_balance_cents":5804313376587,"top_ids":[3466352,1826901,1206199,2363640,1178347]}`

---

## Honest Analysis & Fairness Notes

### What Round 4 proved
- **Matching non-validating `memchr` narrowed the CSV and HTTP gaps:** Rust improved from `0.2632 s → 0.1568 s` on CSV (Blood `0.1335 s`, ~15% faster) and from `0.6166 s → 0.2598 s` on HTTP scanning (Blood `0.1754 s`, ~1.48× faster).
- **Blood's `@derive(std.Json)` streamed 500 MiB of NDJSON ~3.16× faster than `serde_json`:** `0.6250 s` (~839 MB/s) vs `1.9758 s` (~265 MB/s) — both keeping peak RAM under **3.1 MB** (`2.8 MB` Blood, `3.1 MB` Rust)! Note that Blood's 23-byte inline SSO strings avoid heap allocations for short `name`/`role`/`email` fields on every single one of those 3.87 million records, whereas Rust's `String` allocates on the heap for each non-empty field (unless you borrow `&str` with zero-copy deserialization).

### What Round 3 proved
1. **Adding `memchr` to Rust erased the entire log-analyzer gap (`09_log_vs_memchr`):** zero-dep Rust was `0.2292 s` vs Blood `0.1215 s`, but with **`memchr 2.8.4`** it dropped to **`0.1382 s` vs Blood `0.1333 s`** — a practical tie (3.6%).
2. **Blood's `@derive(std.Json)` genuinely crushed `serde_json` (`12_json_roundtrip`):** **1.84× faster median** (`0.0932 s` vs `0.1717 s`), **24% less peak RAM** (`64.1 MB` vs `84.5 MB`), and **half the stripped binary size** (`222 KB` vs `440 KB`) — aided by Blood's SIMD JSON parser and inline 23-byte SSO strings (avoiding heap allocations for short names/roles/emails).
3. **Loopback TCP concurrency is a dead tie (`13_tcp_echo`):** `0.2108 s` (Blood) vs `0.2133 s` (Rust) — within **1.2%**. Note Blood required `BLOOD_THREADS=8` because `std.os` blocking sockets don't yield `PoolTasks` carrier slots (whereas Rust spawned dedicated OS threads directly).
4. **Why `08_csv_vs_crate` and `11_http_vs_crate` still favor Blood (important caveat!):** `csv 1.4.0` implements **full RFC-4180** (quoted fields, escaped quotes, multiline records), and `httparse 1.10.1` implements **full HTTP/1.1 RFC-7230 token/header/version validation**. Our Blood implementations do minimal fast delimiter scanning (`std.bytes.find_byte`), assuming well-formed unquoted CSV and valid HTTP lines.

### Other fairness notes
- **`04_wordfreq` vs `07_wordfreq_secure`:** `04` compared Blood's unseeded `std.Map` (`swar_mix`) against Rust's SipHash `HashMap`; `07` fixed that with Blood's SipHash `std.SecureMap`, and Blood still edged Rust (`2.1886 s` vs `2.3574 s`).
- **Default binary stripping:** `blood build --release` emits **stripped** ELF binaries; `rustc` defaults to **unstripped with `debug_info`** (~2.1–2.4 MB). Cargo and `rustc` sizes above report stripped equivalents for fair comparison.
- **Overflow checks:** Blood keeps overflow checks on in release builds unless `@overflow(wrap)` is applied; `rust_chk` (`-C overflow-checks=yes`) equalizes this.
- **Compile cache:** Blood's `~/.cache/blood` project store was initialized before clean rebuilds (even with `BLOOD_OBJ_CACHE=0`), while `rustc` compiled from scratch with ThinLTO every time.
- **Production reality:** Even with genuinely impressive speed, fast builds, and compact binaries, Blood is still early pre-alpha (`0.0.28`, no backward compatibility before 1.0, experimental Windows support, small ecosystem). Rust remains far safer for production software today.
