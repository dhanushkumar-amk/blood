use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

#[inline(always)]
fn is_ws(b: u8) -> bool {
    b == b' ' || b == b'\n' || b == b'\r' || b == b'\t'
}

#[inline]
fn add_word(counts: &mut HashMap<Vec<u8>, u64>, word: &[u8]) {
    if let Some(c) = counts.get_mut(word) {
        *c += 1;
    } else {
        counts.insert(word.to_vec(), 1);
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: 04_wordfreq <file>");
    let mut file = File::open(&path).expect("failed to open file");
    let mut counts: HashMap<Vec<u8>, u64> = HashMap::with_capacity(8192);
    let mut buf = vec![0u8; 1024 * 1024];
    let mut carry: Vec<u8> = Vec::new();
    let mut total_words: u64 = 0;

    loop {
        let n = file.read(&mut buf).expect("read failed");
        if n == 0 {
            break;
        }
        let data = &buf[..n];
        let mut i = 0;
        while i < n {
            while i < n && is_ws(data[i]) {
                i += 1;
            }
            if i >= n {
                break;
            }
            let start = i;
            while i < n && !is_ws(data[i]) {
                i += 1;
            }
            if i == n {
                carry.extend_from_slice(&data[start..i]);
            } else {
                if !carry.is_empty() {
                    carry.extend_from_slice(&data[start..i]);
                    add_word(&mut counts, &carry);
                    carry.clear();
                } else {
                    add_word(&mut counts, &data[start..i]);
                }
                total_words += 1;
            }
        }
    }

    if !carry.is_empty() {
        add_word(&mut counts, &carry);
        total_words += 1;
    }

    let mut best_word: &[u8] = b"";
    let mut best_count: u64 = 0;
    for (k, &c) in &counts {
        if c > best_count || (c == best_count && k.as_slice() < best_word) {
            best_count = c;
            best_word = k.as_slice();
        }
    }
    let top_word = std::str::from_utf8(best_word).expect("utf8");
    println!("{} {} {} {}", total_words, counts.len(), top_word, best_count);
}
