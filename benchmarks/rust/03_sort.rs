#[inline(always)]
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("invalid n"))
        .unwrap_or(10_000_000);
    let mut v = Vec::with_capacity(n);
    let mut state: u64 = 0x1234_5678_9ABC_DEF0;
    for _ in 0..n {
        v.push(splitmix64(&mut state));
    }
    v.sort_unstable();
    let mut ok = true;
    if n > 1 {
        for i in 0..(n - 1) {
            if v[i] > v[i + 1] {
                ok = false;
            }
        }
    }
    let ok_s = if ok { "ok" } else { "bad" };
    println!("{} {} {} {}", v[0], v[n / 2], v[n - 1], ok_s);
}
