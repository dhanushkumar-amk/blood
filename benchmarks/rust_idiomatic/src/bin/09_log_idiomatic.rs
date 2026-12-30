use memchr::{memchr, memmem};
use std::fs::File;
use std::io::Read;

#[inline(always)]
fn parse_u64_slice(s: &[u8]) -> u64 {
    let mut acc: u64 = 0;
    for &b in s {
        if b < b'0' || b > b'9' {
            break;
        }
        acc = acc * 10 + (b - b'0') as u64;
    }
    acc
}

fn process_log_line(line: &[u8], finder: &memmem::Finder<'_>, lats: &mut Vec<u64>) -> (u64, u64, u64) {
    if line.is_empty() {
        return (0, 0, 0);
    }
    let s1 = memchr(b' ', line).unwrap_or(line.len());
    let s2 = s1 + 1 + memchr(b' ', &line[s1 + 1..]).unwrap_or(line.len() - s1 - 1);
    let s3 = s2 + 1 + memchr(b' ', &line[s2 + 1..]).unwrap_or(line.len() - s2 - 1);
    let s4 = s3 + 1 + memchr(b' ', &line[s3 + 1..]).unwrap_or(line.len() - s3 - 1);
    let s5 = s4 + 1 + memchr(b' ', &line[s4 + 1..]).unwrap_or(line.len() - s4 - 1);
    let path = &line[(s2 + 1)..s3];
    let status = parse_u64_slice(&line[(s3 + 1)..s4]);
    let c2 = if status >= 200 && status < 300 { 1 } else { 0 };
    let c4 = if status >= 400 && status < 500 { 1 } else { 0 };
    let c5 = if status >= 500 { 1 } else { 0 };
    if finder.find(path).is_some() {
        let lat = parse_u64_slice(&line[(s4 + 1)..s5]);
        lats.push(lat);
    }
    (c2, c4, c5)
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: 09_log_idiomatic <log>");
    let mut file = File::open(&path).expect("open failed");
    let finder = memmem::Finder::new(b"/api/checkout");
    let mut buf = vec![0u8; 1024 * 1024];
    let mut carry: Vec<u8> = Vec::new();
    let mut lats: Vec<u64> = Vec::with_capacity(550_000);
    let mut total: u64 = 0;
    let mut s2xx: u64 = 0;
    let mut s4xx: u64 = 0;
    let mut s5xx: u64 = 0;

    loop {
        let n = file.read(&mut buf).expect("read failed");
        if n == 0 {
            break;
        }
        let data = &buf[..n];
        let mut at = 0;
        while at < n {
            match memchr(b'\n', &data[at..n]) {
                None => {
                    carry.extend_from_slice(&data[at..n]);
                    break;
                }
                Some(rel) => {
                    let nl = at + rel;
                    let end = if nl > at && data[nl - 1] == b'\r' { nl - 1 } else { nl };
                    if !carry.is_empty() {
                        carry.extend_from_slice(&data[at..end]);
                        let (c2, c4, c5) = process_log_line(&carry, &finder, &mut lats);
                        s2xx += c2; s4xx += c4; s5xx += c5; total += 1;
                        carry.clear();
                    } else {
                        let (c2, c4, c5) = process_log_line(&data[at..end], &finder, &mut lats);
                        s2xx += c2; s4xx += c4; s5xx += c5; total += 1;
                    }
                    at = nl + 1;
                }
            }
        }
    }
    if !carry.is_empty() {
        let (c2, c4, c5) = process_log_line(&carry, &finder, &mut lats);
        s2xx += c2; s4xx += c4; s5xx += c5; total += 1;
    }

    lats.sort_unstable();
    let m = lats.len();
    let p50 = if m > 0 { lats[(m * 50) / 100] } else { 0 };
    let p95 = if m > 0 { lats[(m * 95) / 100] } else { 0 };
    let p99 = if m > 0 { lats[(m * 99) / 100] } else { 0 };
    println!("{} {} {} {} {} {} {} {}", total, s2xx, s4xx, s5xx, m, p50, p95, p99);
}
