use memchr::memchr;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;

#[derive(Deserialize)]
struct User {
    id: u64,
    #[allow(dead_code)]
    name: String,
    #[allow(dead_code)]
    email: String,
    role: String,
    active: bool,
    balance_cents: i64,
    #[allow(dead_code)]
    score: u64,
}

#[derive(Serialize)]
struct Summary {
    total: u64,
    active_count: u64,
    admin_count: u64,
    active_balance_cents: i64,
    top_ids: Vec<u64>,
}

fn process_line(
    line: &[u8],
    total: &mut u64,
    active_count: &mut u64,
    admin_count: &mut u64,
    active_balance_cents: &mut i64,
    top: &mut Vec<(i64, u64)>,
) {
    if line.is_empty() { return; }
    let u: User = serde_json::from_slice(line).expect("json line error");
    *total += 1;
    if u.role == "admin" {
        *admin_count += 1;
    }
    if u.active {
        *active_count += 1;
        *active_balance_cents += u.balance_cents;
        if top.len() < 5 || u.balance_cents > top[4].0 || (u.balance_cents == top[4].0 && u.id < top[4].1) {
            top.push((u.balance_cents, u.id));
            top.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            if top.len() > 5 {
                top.pop();
            }
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: 14_ndjson_stream <ndjson>");
    let mut file = File::open(&path).expect("open failed");
    let mut buf = vec![0u8; 1024 * 1024];
    let mut carry: Vec<u8> = Vec::new();
    let mut total: u64 = 0;
    let mut active_count: u64 = 0;
    let mut admin_count: u64 = 0;
    let mut active_balance_cents: i64 = 0;
    let mut top: Vec<(i64, u64)> = Vec::with_capacity(6);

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
                        process_line(&carry, &mut total, &mut active_count, &mut admin_count, &mut active_balance_cents, &mut top);
                        carry.clear();
                    } else {
                        process_line(&data[at..end], &mut total, &mut active_count, &mut admin_count, &mut active_balance_cents, &mut top);
                    }
                    at = nl + 1;
                }
            }
        }
    }
    if !carry.is_empty() {
        process_line(&carry, &mut total, &mut active_count, &mut admin_count, &mut active_balance_cents, &mut top);
    }

    let summary = Summary {
        total,
        active_count,
        admin_count,
        active_balance_cents,
        top_ids: top.into_iter().map(|(_, id)| id).collect(),
    };
    println!("{}", serde_json::to_string(&summary).unwrap());
}
