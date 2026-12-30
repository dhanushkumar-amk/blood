use std::hint::black_box;

#[allow(dead_code)]
struct Node {
    a: u64,
    b: u64,
    c: u64,
    d: u64,
}

fn run_alloc(n: u64) -> u64 {
    let ring_size: usize = 1024;
    let mut ring: Vec<Box<Node>> = Vec::with_capacity(ring_size);
    for i in 0..ring_size as u64 {
        ring.push(Box::new(Node { a: i, b: i + 1, c: i + 2, d: i + 3 }));
    }

    let mut sum: u64 = 0;
    for i in 0..n {
        let idx = (i & 1023) as usize;
        let next_node = Box::new(Node {
            a: black_box(i),
            b: i.wrapping_mul(3),
            c: i ^ sum,
            d: i.wrapping_add(7),
        });
        let old = std::mem::replace(&mut ring[idx], next_node);
        let inner = *old;
        sum = sum.wrapping_add(black_box(inner.a.wrapping_add(inner.d)));
    }

    for node in &ring {
        sum = sum.wrapping_add(node.a);
    }
    sum
}

fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("invalid n"))
        .unwrap_or(10_000_000);
    println!("{}", run_alloc(n));
}
