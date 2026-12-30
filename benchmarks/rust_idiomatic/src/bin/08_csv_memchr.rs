use memchr::memchr;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

#[derive(Clone, Copy)]
struct Stats {
    count: u64,
    sum_cents: u64,
    max_cents: u64,
}

#[inline(always)]
fn parse_u64_slice(s: &[u8]) -> u64 {
    let mut acc: u64 = 0;
    for &b in s {
        acc = acc * 10 + (b - b'0') as u64;
    }
    acc
}

fn process_line(line: &[u8], groups: &mut HashMap<Vec<u8>, Stats>, key_buf: &mut Vec<u8>) -> u64 {
    if line.is_empty() || line[0] == b'o' {
        return 0;
    }
    let c1 = memchr(b',', line).unwrap_or(line.len());
    let c2 = c1 + 1 + memchr(b',', &line[c1 + 1..]).unwrap_or(line.len() - c1 - 1);
    let c3 = c2 + 1 + memchr(b',', &line[c2 + 1..]).unwrap_or(line.len() - c2 - 1);
    let c4 = c3 + 1 + memchr(b',', &line[c3 + 1..]).unwrap_or(line.len() - c3 - 1);
    let c5 = c4 + 1 + memchr(b',', &line[c4 + 1..]).unwrap_or(line.len() - c4 - 1);
    let status = &line[(c5 + 1)..];
    if status == b"paid" {
        let amt = parse_u64_slice(&line[(c4 + 1)..c5]);
        key_buf.clear();
        key_buf.extend_from_slice(&line[(c2 + 1)..c3]);
        key_buf.push(b'|');
        key_buf.extend_from_slice(&line[(c3 + 1)..c4]);
        if let Some(st) = groups.get_mut(key_buf.as_slice()) {
            st.count += 1;
            st.sum_cents += amt;
            if amt > st.max_cents {
                st.max_cents = amt;
            }
        } else {
            groups.insert(key_buf.clone(), Stats { count: 1, sum_cents: amt, max_cents: amt });
        }
        return amt;
    }
    0
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: 08_csv_memchr <csv>");
    let mut file = File::open(&path).expect("open failed");
    let mut groups: HashMap<Vec<u8>, Stats> = HashMap::with_capacity(128);
    let mut buf = vec![0u8; 1024 * 1024];
    let mut carry: Vec<u8> = Vec::new();
    let mut key_buf: Vec<u8> = Vec::with_capacity(64);
    let mut paid_count: u64 = 0;
    let mut total_cents: u64 = 0;

    loop {
        let n = file.read(&mut buf).expect("read failed");
        if n == 0 { break; }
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
                        let amt = process_line(&carry, &mut groups, &mut key_buf);
                        if amt > 0 { paid_count += 1; total_cents += amt; }
                        carry.clear();
                    } else {
                        let amt = process_line(&data[at..end], &mut groups, &mut key_buf);
                        if amt > 0 { paid_count += 1; total_cents += amt; }
                    }
                    at = nl + 1;
                }
            }
        }
    }
    if !carry.is_empty() {
        let amt = process_line(&carry, &mut groups, &mut key_buf);
        if amt > 0 { paid_count += 1; total_cents += amt; }
    }

    let mut rows: Vec<(String, Stats)> = groups
        .into_iter()
        .map(|(k, v)| (String::from_utf8(k).unwrap(), v))
        .collect();
    rows.sort_by(|a, b| b.1.sum_cents.cmp(&a.1.sum_cents).then_with(|| a.0.cmp(&b.0)));
    let (top_k, top_s) = &rows[0];
    println!("{} {} {} {} {} {} {}", paid_count, total_cents, rows.len(), top_k, top_s.sum_cents, top_s.count, top_s.max_cents);
}
