use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy)]
struct Range {
    start: u64,
    end: u64,
}

#[inline]
fn is_prime(x: u64) -> bool {
    if x < 2 {
        return false;
    }
    if x == 2 {
        return true;
    }
    if x % 2 == 0 {
        return false;
    }
    let mut d: u64 = 3;
    while d * d <= x {
        if x % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

fn count_range(r: Range) -> u64 {
    let mut count: u64 = 0;
    for x in r.start..r.end {
        if is_prime(x) {
            count += 1;
        }
    }
    count
}

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("invalid n"))
        .unwrap_or(2_000_000);
    let chunk_size: u64 = 4096;
    let mut chunks = Vec::new();
    let mut s: u64 = 2;
    while s <= n {
        let e = std::cmp::min(s + chunk_size, n + 1);
        chunks.push(Range { start: s, end: e });
        s = e;
    }
    let threads = std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(1);
    let next = AtomicUsize::new(0);
    let total: u64 = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(threads);
        for _ in 0..threads {
            let chunks_ref = &chunks;
            let next_ref = &next;
            handles.push(scope.spawn(move || {
                let mut local: u64 = 0;
                loop {
                    let idx = next_ref.fetch_add(1, Ordering::Relaxed);
                    if idx >= chunks_ref.len() {
                        break;
                    }
                    local += count_range(chunks_ref[idx]);
                }
                local
            }));
        }
        let mut sum = 0u64;
        for h in handles {
            sum += h.join().expect("thread panicked");
        }
        sum
    });
    println!("{}", total);
}
