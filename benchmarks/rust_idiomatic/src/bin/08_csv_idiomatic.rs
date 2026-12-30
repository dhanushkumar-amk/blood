use std::collections::HashMap;
use std::fs::File;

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

fn main() {
    let path = std::env::args().nth(1).expect("usage: 08_csv_idiomatic <csv>");
    let file = File::open(&path).expect("open failed");
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .buffer_capacity(1024 * 1024)
        .from_reader(file);

    let mut groups: HashMap<Vec<u8>, Stats> = HashMap::with_capacity(128);
    let mut record = csv::ByteRecord::new();
    let mut key_buf: Vec<u8> = Vec::with_capacity(64);
    let mut paid_count: u64 = 0;
    let mut total_cents: u64 = 0;

    while rdr.read_byte_record(&mut record).expect("csv read failed") {
        if record.get(5) == Some(b"paid") {
            let amt = parse_u64_slice(&record[4]);
            key_buf.clear();
            key_buf.extend_from_slice(&record[2]);
            key_buf.push(b'|');
            key_buf.extend_from_slice(&record[3]);
            if let Some(st) = groups.get_mut(key_buf.as_slice()) {
                st.count += 1;
                st.sum_cents += amt;
                if amt > st.max_cents {
                    st.max_cents = amt;
                }
            } else {
                groups.insert(key_buf.clone(), Stats { count: 1, sum_cents: amt, max_cents: amt });
            }
            paid_count += 1;
            total_cents += amt;
        }
    }

    let mut rows: Vec<(String, Stats)> = groups
        .into_iter()
        .map(|(k, v)| (String::from_utf8(k).unwrap(), v))
        .collect();
    rows.sort_by(|a, b| b.1.sum_cents.cmp(&a.1.sum_cents).then_with(|| a.0.cmp(&b.0)));
    let (top_k, top_s) = &rows[0];
    println!("{} {} {} {} {} {} {}", paid_count, total_cents, rows.len(), top_k, top_s.sum_cents, top_s.count, top_s.max_cents);
}
