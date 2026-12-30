fn run_matmul(n: usize) -> f64 {
    let total = n * n;
    let mut a = vec![0.0f64; total];
    let mut b = vec![0.0f64; total];
    let mut c = vec![0.0f64; total];

    for i in 0..n {
        let row = i * n;
        for j in 0..n {
            a[row + j] = ((i * 131 + j * 17) % 100) as f64 / 10.0;
            b[row + j] = ((i * 7 + j * 251) % 100) as f64 / 10.0;
        }
    }

    for i in 0..n {
        let a_row = i * n;
        for k in 0..n {
            let aik = a[a_row + k];
            let b_row = k * n;
            for j in 0..n {
                c[a_row + j] = c[a_row + j] + aik * b[b_row + j];
            }
        }
    }

    let mut sum = c[0] + c[total - 1];
    for i in 0..n {
        sum += c[i * n + i];
    }
    sum
}

fn main() {
    let n: usize = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("invalid n"))
        .unwrap_or(1000);
    println!("{:.6}", run_matmul(n));
}
