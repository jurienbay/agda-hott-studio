use anyhow::Result;
use futures::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;
use tokio_tungstenite::accept_hdr_async;
use tokio_tungstenite::tungstenite::{
    handshake::server::{Request, Response},
    Message,
};

type RoomMap = Arc<Mutex<HashMap<String, broadcast::Sender<String>>>>;

#[tokio::main]
async fn main() -> Result<()> {
    let bind_addr = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("RELAY_BIND").ok())
        .unwrap_or_else(|| "0.0.0.0:9420".to_string());

    let listener = TcpListener::bind(&bind_addr).await?;
    println!(
        "🌐 Agda HoTT Studio Room Relay listening on ws://{}",
        bind_addr
    );

    let rooms: RoomMap = Arc::new(Mutex::new(HashMap::new()));
    let started_at = Instant::now();

    while let Ok((stream, peer_addr)) = listener.accept().await {
        let rooms_clone = rooms.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_client(stream, rooms_clone, started_at).await {
                eprintln!("[{}] connection closed: {}", peer_addr, e);
            }
        });
    }
    Ok(())
}

async fn handle_client(mut stream: TcpStream, rooms: RoomMap, started_at: Instant) -> Result<()> {
    // Peek at the HTTP request line/headers without consuming bytes from the stream
    let mut peek_buf = [0u8; 512];
    if let Ok(n) = stream.peek(&mut peek_buf).await {
        let head = String::from_utf8_lossy(&peek_buf[..n]);
        let is_health = head.starts_with("GET /health")
            && !head.to_ascii_lowercase().contains("upgrade: websocket");
        if is_health {
            let (active_rooms, connected_peers) = {
                let map = rooms.lock().unwrap_or_else(|e| e.into_inner());
                let peers: usize = map.values().map(|tx| tx.receiver_count()).sum();
                (map.len(), peers)
            };
            let body = format!(
                "{{\"status\":\"ok\",\"version\":\"{}\",\"uptime_secs\":{},\"active_rooms\":{},\"connected_peers\":{}}}\n",
                env!("CARGO_PKG_VERSION"),
                started_at.elapsed().as_secs(),
                active_rooms,
                connected_peers
            );
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            stream.write_all(resp.as_bytes()).await?;
            stream.shutdown().await?;
            return Ok(());
        }
    }

    let mut room_name = "default".to_string();

    let ws_stream = accept_hdr_async(stream, |req: &Request, resp: Response| {
        let path = req.uri().path().trim_matches('/');
        if let Some(name) = path.strip_prefix("room/") {
            if !name.is_empty() {
                room_name = name.to_string();
            }
        } else if !path.is_empty() {
            room_name = path.to_string();
        }
        Ok(resp)
    })
    .await?;

    let (tx, mut rx) = {
        let mut map = rooms.lock().unwrap_or_else(|e| e.into_inner());
        let sender = map
            .entry(room_name.clone())
            .or_insert_with(|| broadcast::channel::<String>(256).0)
            .clone();
        let receiver = sender.subscribe();
        (sender, receiver)
    };

    let (mut sink, mut source) = ws_stream.split();

    loop {
        tokio::select! {
            incoming = source.next() => {
                match incoming {
                    Some(Ok(Message::Text(raw))) => {
                        let _ = tx.send(raw.to_string());
                    }
                    Some(Ok(_)) => {}
                    _ => break,
                }
            }
            outbound = rx.recv() => {
                match outbound {
                    Ok(msg) => {
                        if sink.send(Message::Text(msg.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
        }
    }

    drop(rx);

    // Garbage-collect room entry once all peers have left
    let mut map = rooms.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(sender) = map.get(&room_name)
        && sender.receiver_count() == 0
    {
        map.remove(&room_name);
    }

    Ok(())
}
