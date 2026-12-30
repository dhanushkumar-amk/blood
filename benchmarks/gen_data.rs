use std::fs::File;
use std::io::{BufWriter, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out_path = &args[1];
    let target: usize = args[2].parse().unwrap();
    let consonants = b"bcdfghjklmnpqrstvwxyz";
    let vowels = b"aeiou";
    let mut state: u64 = 0x9E3779B97F4A7C15;
    let mut nxt = || -> u64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state
    };
    let mut vocab: Vec<Vec<u8>> = Vec::with_capacity(5000);
    for _ in 0..5000 {
        let len = 3 + (nxt() % 8) as usize;
        let mut w = Vec::with_capacity(len);
        for k in 0..len {
            if k % 2 == 0 {
                w.push(consonants[(nxt() as usize) % consonants.len()]);
            } else {
                w.push(vowels[(nxt() as usize) % vowels.len()]);
            }
        }
        vocab.push(w);
    }
    let file = File::create(out_path).unwrap();
    let mut writer = BufWriter::with_capacity(4 * 1024 * 1024, file);
    let mut written: usize = 0;
    let mut words: u64 = 0;
    while written < target {
        let r = (nxt() & 0xFFFF) as usize;
        let idx = if r < 20000 { r % 50 } else if r < 45000 { r % 500 } else { r % 5000 };
        let w = &vocab[idx];
        words += 1;
        let sep = if words % 16 == 0 { b'\n' } else { b' ' };
        let need = w.len() + 1;
        if written + need > target {
            let remain = target - written;
            if remain > 1 {
                writer.write_all(&w[..remain.min(w.len())]).unwrap();
                written += remain.min(w.len());
            }
            if written < target {
                writer.write_all(b"\n").unwrap();
                written += 1;
            }
            break;
        }
        writer.write_all(w).unwrap();
        writer.write_all(&[sep]).unwrap();
        written += need;
    }
    writer.flush().unwrap();
    eprintln!("Generated {}: {} bytes, {} words", out_path, written, words);
}
