use anyhow::Result;
use futures::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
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

    while let Ok((stream, peer_addr)) = listener.accept().await {
        let rooms_clone = rooms.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_client(stream, rooms_clone).await {
                eprintln!("[{}] connection closed: {}", peer_addr, e);
            }
        });
    }
    Ok(())
}

async fn handle_client(stream: TcpStream, rooms: RoomMap) -> Result<()> {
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
