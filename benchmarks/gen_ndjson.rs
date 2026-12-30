use std::fs::File;
use std::io::{BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out_path = &args[1];
    let target: usize = args[2].parse().unwrap();

    let roles = ["user", "user", "user", "editor", "admin", "viewer"];
    let first = ["alice", "bob", "carol", "dave", "eve", "frank", "grace", "heidi", "ivan", "judy"];
    let last = ["smith", "jones", "patel", "kim", "chen", "garcia", "miller", "davis"];
    let domains = ["example.com", "acme.io", "bench.dev", "mail.org"];

    let mut state: u64 = 0xCAFEBABE12345678;
    let mut nxt = || -> u64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state
    };

    let f = File::create(out_path).unwrap();
    let mut w = BufWriter::with_capacity(4 * 1024 * 1024, f);
    let mut written: usize = 0;
    let mut i: u64 = 0;
    let mut line = String::with_capacity(192);
    while written < target {
        i += 1;
        let fn_ = first[(nxt() as usize) % first.len()];
        let ln_ = last[(nxt() as usize) % last.len()];
        let dom = domains[(nxt() as usize) % domains.len()];
        let role = roles[(nxt() as usize) % roles.len()];
        let active = (nxt() & 3) != 0;
        let balance = (nxt() % 5_000_000) as i64 - 500_000;
        let score = nxt() % 100_000;
        line.clear();
        use std::fmt::Write as _;
        writeln!(
            &mut line,
            "{{\"id\":{},\"name\":\"{} {}\",\"email\":\"{}.{}{}@{}\",\"role\":\"{}\",\"active\":{},\"balance_cents\":{},\"score\":{}}}",
            i, fn_, ln_, fn_, ln_, i % 1000, dom, role, active, balance, score
        ).unwrap();
        w.write_all(line.as_bytes()).unwrap();
        written += line.len();
    }
    w.flush().unwrap();
    eprintln!("Generated {}: {} bytes, {} records", out_path, written, i);
}
