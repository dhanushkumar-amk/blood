use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

const MSG_SIZE: usize = 128;

fn main() {
    let rounds_per_client: u64 = std::env::args()
        .nth(1)
        .map(|s| s.parse().expect("invalid rounds"))
        .unwrap_or(10_000);
    let num_clients: usize = 4;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind failed");
    let addr = listener.local_addr().expect("local_addr failed");

    let total_bytes: u64 = std::thread::scope(|scope| {
        let server = scope.spawn(move || {
            let mut handlers = Vec::with_capacity(num_clients);
            for _ in 0..num_clients {
                let (mut sock, _) = listener.accept().expect("accept failed");
                sock.set_nodelay(true).expect("nodelay failed");
                handlers.push(scope.spawn(move || {
                    let mut buf = [0u8; MSG_SIZE];
                    loop {
                        match sock.read(&mut buf) {
                            Ok(0) => break,
                            Ok(n) => sock.write_all(&buf[..n]).expect("write failed"),
                            Err(e) => panic!("read failed: {}", e),
                        }
                    }
                }));
            }
            for h in handlers {
                h.join().expect("handler panicked");
            }
        });

        let mut clients = Vec::with_capacity(num_clients);
        for cid in 0..num_clients {
            clients.push(scope.spawn(move || -> u64 {
                let mut sock = TcpStream::connect(addr).expect("connect failed");
                sock.set_nodelay(true).expect("nodelay failed");
                let mut payload = [b'A' + (cid as u8); MSG_SIZE];
                let mut recv_buf = [0u8; MSG_SIZE];
                let mut bytes: u64 = 0;
                for r in 0..rounds_per_client {
                    payload[0] = (r & 0xFF) as u8;
                    sock.write_all(&payload).expect("client write failed");
                    sock.read_exact(&mut recv_buf).expect("client read failed");
                    if recv_buf[0] != payload[0] {
                        panic!("echo mismatch");
                    }
                    bytes += MSG_SIZE as u64;
                }
                bytes
            }));
        }

        let mut sum: u64 = 0;
        for c in clients {
            sum += c.join().expect("client panicked");
        }
        server.join().expect("server panicked");
        sum
    });

    println!("{} {}", num_clients as u64 * rounds_per_client, total_bytes);
}
