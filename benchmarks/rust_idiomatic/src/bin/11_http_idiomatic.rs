const REQ_GET: &[u8] = b"GET /api/v1/users/42?expand=roles HTTP/1.1\r\nHost: api.example.com\r\nUser-Agent: bench/1.0\r\nAccept: application/json\r\nConnection: keep-alive\r\n\r\n";
const REQ_POST: &[u8] = b"POST /api/v1/orders HTTP/1.1\r\nHost: shop.example.com\r\nUser-Agent: bench/1.0\r\nContent-Type: application/json\r\ncontent-length: 27\r\n\r\n{\"item\":\"book\",\"qty\":3}    ";

#[inline(always)]
fn parse_u64_trimmed(s: &[u8]) -> u64 {
    let mut i = 0;
    while i < s.len() && s[i] == b' ' {
        i += 1;
    }
    let mut acc: u64 = 0;
    while i < s.len() && s[i] >= b'0' && s[i] <= b'9' {
        acc = acc * 10 + (s[i] - b'0') as u64;
        i += 1;
    }
    acc
}

fn main() {
    let iters: u64 = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("invalid iters"))
        .unwrap_or(5_000_000);
    let mut gets: u64 = 0;
    let mut posts: u64 = 0;
    let mut total_hdrs: u64 = 0;
    let mut total_cl: u64 = 0;
    let mut hdr_buf = [httparse::EMPTY_HEADER; 16];

    for i in 0..iters {
        let raw = if (i & 1) == 0 { REQ_GET } else { REQ_POST };
        let mut req = httparse::Request::new(&mut hdr_buf);
        let status = req.parse(raw).expect("parse error");
        assert!(status.is_complete());
        match req.method {
            Some("GET") => gets += 1,
            Some("POST") => posts += 1,
            _ => {}
        }
        total_hdrs += req.headers.len() as u64;
        for h in req.headers.iter() {
            if h.name.eq_ignore_ascii_case("Content-Length") {
                total_cl += parse_u64_trimmed(h.value);
            }
        }
    }
    println!("{} {} {} {}", gets, posts, total_hdrs, total_cl);
}
