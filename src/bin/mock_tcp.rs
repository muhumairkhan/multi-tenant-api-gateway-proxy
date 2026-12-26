use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8081").await?;
    println!("Raw TCP mock listening on 127.0.0.1:8081");

    loop {
        let (socket, addr) = listener.accept().await?;
        tokio::spawn(async move {
            let (mut read_half, mut write_half) = socket.into_split();
            let mut buf = vec![0u8; 4096];

            match read_half.read(&mut buf).await {
                Ok(0) => println!("Client {addr} closed connection"),
                Ok(n) => {
                    let raw_http = String::from_utf8_lossy(&buf[..n]);
                    println!("--- Received from {addr} ---\n{raw_http}");

                    let body = r#"{"status":"ok","source":"raw-tcp"}"#;
                    let response = format!(
                        "HTTP/1.1 200 OK\r\n\
                         Content-Type: application/json\r\n\
                         Content-Length: {}\r\n\
                         Connection: close\r\n\r\n\
                         {}",
                        body.len(),
                        body
                    );

                    let _ = write_half.write_all(response.as_bytes()).await;
                }
                Err(e) => eprintln!("Read error: {e}"),
            }
        });
    }
}
