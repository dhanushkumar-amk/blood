use serde::{Deserialize, Serialize};
use std::fs;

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

fn main() {
    let path = std::env::args().nth(1).expect("usage: 12_json_roundtrip <json>");
    let bytes = fs::read(&path).expect("read failed");
    let users: Vec<User> = serde_json::from_slice(&bytes).expect("json decode failed");

    let mut active_count: u64 = 0;
    let mut admin_count: u64 = 0;
    let mut active_balance_cents: i64 = 0;
    let mut top: Vec<(i64, u64)> = Vec::with_capacity(6);

    for u in &users {
        if u.role == "admin" {
            admin_count += 1;
        }
        if u.active {
            active_count += 1;
            active_balance_cents += u.balance_cents;
            if top.len() < 5 || u.balance_cents > top[4].0 || (u.balance_cents == top[4].0 && u.id < top[4].1) {
                top.push((u.balance_cents, u.id));
                top.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
                if top.len() > 5 {
                    top.pop();
                }
            }
        }
    }

    let summary = Summary {
        total: users.len() as u64,
        active_count,
        admin_count,
        active_balance_cents,
        top_ids: top.into_iter().map(|(_, id)| id).collect(),
    };
    let encoded = serde_json::to_string(&summary).expect("json encode failed");
    println!("{}", encoded);
}
