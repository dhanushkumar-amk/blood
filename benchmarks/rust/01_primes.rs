fn count_primes(n: u64) -> u64 {
    if n < 2 {
        return 0;
    }
    let nu = n as usize;
    let mut is_prime = vec![1u8; nu + 1];
    is_prime[0] = 0;
    is_prime[1] = 0;
    let mut i: usize = 2;
    while i * i <= nu {
        if is_prime[i] == 1 {
            let mut j: usize = i * i;
            while j <= nu {
                is_prime[j] = 0;
                j += i;
            }
        }
        i += 1;
    }
    let mut count: u64 = 0;
    for k in 2..=nu {
        if is_prime[k] == 1 {
            count += 1;
        }
    }
    count
}

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("invalid n"))
        .unwrap_or(10_000_000);
    println!("{}", count_primes(n));
}
