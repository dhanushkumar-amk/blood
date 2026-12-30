use memchr::memchr;

const REQ_GET: &[u8] = b"GET /api/v1/users/42?expand=roles HTTP/1.1\r\nHost: api.example.com\r\nUser-Agent: bench/1.0\r\nAccept: application/json\r\nConnection: keep-alive\r\n\r\n";
const REQ_POST: &[u8] = b"POST /api/v1/orders HTTP/1.1\r\nHost: shop.example.com\r\nUser-Agent: bench/1.0\r\nContent-Type: application/json\r\ncontent-length: 27\r\n\r\n{\"item\":\"book\",\"qty\":3}    ";

#[inline(always)]
fn parse_u64_trimmed(s: &[u8]) -> u64 {
    let mut i = 0;
    while i < s.len() && s[i] == b' ' { i += 1; }
    let mut acc: u64 = 0;
    while i < s.len() && s[i] >= b'0' && s[i] <= b'9' {
        acc = acc * 10 + (s[i] - b'0') as u64;
        i += 1;
    }
    acc
}

fn parse_request(raw: &[u8]) -> (u64, u64, u64, u64) {
    let line_end = memchr(b'\r', raw).unwrap_or(raw.len());
    let req_line = &raw[..line_end];
    let sp1 = memchr(b' ', req_line).unwrap_or(req_line.len());
    let method = &req_line[..sp1];
    let is_get = if method == b"GET" { 1 } else { 0 };
    let is_post = if method == b"POST" { 1 } else { 0 };

    let mut pos = line_end + 2;
    let mut content_len: u64 = 0;
    let mut headers: u64 = 0;
    while pos + 1 < raw.len() {
        if raw[pos] == b'\r' && raw[pos + 1] == b'\n' {
            break;
        }
        let eol = pos + memchr(b'\r', &raw[pos..]).unwrap_or(raw.len() - pos);
        let colon = pos + memchr(b':', &raw[pos..eol]).unwrap_or(eol - pos);
        if colon < eol {
            headers += 1;
            if raw[pos..colon].eq_ignore_ascii_case(b"Content-Length") {
                content_len = parse_u64_trimmed(&raw[(colon + 1)..eol]);
            }
        }
        pos = eol + 2;
    }
    (is_get, is_post, headers, content_len)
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
    for i in 0..iters {
        let req = if (i & 1) == 0 { REQ_GET } else { REQ_POST };
        let (g, p, h, cl) = parse_request(req);
        gets += g;
        posts += p;
        total_hdrs += h;
        total_cl += cl;
    }
    println!("{} {} {} {}", gets, posts, total_hdrs, total_cl);
}
