use std::fs::File;
use std::io::{BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = &args[1];
    let out_path = &args[2];
    let rows: u64 = args[3].parse().unwrap();

    let mut state: u64 = 0xD1B54A32D192ED03;
    let mut nxt = || -> u64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state
    };

    let f = File::create(out_path).unwrap();
    let mut w = BufWriter::with_capacity(4 * 1024 * 1024, f);

    if mode == "csv" {
        let regions = ["us-east", "us-west", "eu-west", "eu-central", "ap-south", "ap-east"];
        let cats = ["books", "electronics", "clothing", "home", "toys", "sports", "food", "music"];
        let statuses = ["paid", "paid", "paid", "paid", "pending", "refunded", "cancelled", "paid"];
        w.write_all(b"order_id,user_id,region,category,amount_cents,status\n").unwrap();
        for i in 1..=rows {
            let uid = 1 + (nxt() % 500_000);
            let reg = regions[(nxt() as usize) % regions.len()];
            let cat = cats[(nxt() as usize) % cats.len()];
            let amt = 100 + (nxt() % 250_000);
            let st = statuses[(nxt() as usize) % statuses.len()];
            writeln!(w, "{},{},{},{},{},{}", i, uid, reg, cat, amt, st).unwrap();
        }
    } else if mode == "log" {
        let methods = ["GET", "GET", "GET", "POST", "PUT", "DELETE"];
        let paths = [
            "/api/items",
            "/api/search",
            "/api/checkout",
            "/api/checkout/confirm",
            "/api/users/profile",
            "/healthz",
            "/static/app.js",
            "/api/cart",
        ];
        let codes = [200, 200, 200, 200, 201, 204, 400, 401, 404, 429, 500, 502, 503];
        for i in 0..rows {
            let m = methods[(nxt() as usize) % methods.len()];
            let p = paths[(nxt() as usize) % paths.len()];
            let c = codes[(nxt() as usize) % codes.len()];
            let lat = if c >= 500 {
                50 + (nxt() % 1950)
            } else if c >= 400 {
                10 + (nxt() % 300)
            } else {
                2 + (nxt() % 180)
            };
            let ip3 = nxt() % 255;
            let ip4 = 1 + (nxt() % 254);
            let sec = i % 60;
            let min = (i / 60) % 60;
            let hr = (i / 3600) % 24;
            writeln!(
                w,
                "2026-12-30T{:02}:{:02}:{:02}Z {} {} {} {}ms 10.0.{}.{}",
                hr, min, sec, m, p, c, lat, ip3, ip4
            ).unwrap();
        }
    }
    w.flush().unwrap();
}
