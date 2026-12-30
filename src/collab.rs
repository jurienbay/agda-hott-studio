use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::collections::{hash_map::RandomState, HashMap};
use std::hash::BuildHasher;
use std::time::{Duration, Instant};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, mpsc};
use tokio_tungstenite::{accept_async, connect_async, tungstenite::Message};
use yrs::updates::decoder::Decode;
use yrs::updates::encoder::Encode;
use yrs::{Doc, GetString, ReadTxn, StateVector, Text, Transact, Update};

use crate::CollabMode;

const BUFFER_KEY: &str = "agda_buffer";
const SEED_GRACE_PERIOD: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CollabMsg {
    Hello {
        peer_id: u64,
        name: String,
        color: [u8; 3],
    },
    /// Request full CRDT state relative to `state_vector`
    SyncStep1 {
        peer_id: u64,
        state_vector: Vec<u8>,
    },
    /// Binary `yrs` update delta (for `.agda` text CRDT)
    SyncUpdate {
        peer_id: u64,
        update: Vec<u8>,
    },
    /// Ephemeral peer cursor + active `{! !}` goal
    CursorMove {
        peer_id: u64,
        char_offset: usize,
        active_goal: Option<usize>,
    },
    /// Ephemeral in-progress stylus stroke points `(nx, ny, pressure)`
    LiveInk {
        peer_id: u64,
        points: Vec<(f32, f32, f32)>,
    },
    /// Durable completed stroke appended to the shared blackboard
    CommitStroke {
        peer_id: u64,
        color: [u8; 3],
        points: Vec<(f32, f32, f32)>,
    },
    /// Clear shared blackboard strokes
    ClearPad {
        peer_id: u64,
    },
    #[serde(skip)]
    Disconnected(String),
}

#[derive(Debug, Clone)]
pub struct RemotePeer {
    pub name: String,
    pub color: [u8; 3],
    pub cursor_char: usize,
    pub active_goal: Option<usize>,
    pub live_stroke: Vec<(f32, f32, f32)>,
}

pub struct CollabSession {
    pub peer_id: u64,
    pub peer_name: String,
    pub peer_color: [u8; 3],
    pub endpoint_label: String,
    pub invite_cmd: String,
    pub connected: bool,
    doc: Doc,
    seed_pending: Option<String>,
    joined_at: Instant,
    out_tx: mpsc::UnboundedSender<CollabMsg>,
    pub rx: mpsc::UnboundedReceiver<CollabMsg>,
    pub peers: HashMap<u64, RemotePeer>,
}

impl CollabSession {
    /// Initializes a `CollabSession` from CLI `CollabMode`, falling back to `default_relay` when needed.
    pub async fn from_mode(
        mode: CollabMode,
        default_relay: &str,
        initial_text: &str,
    ) -> Result<Option<Self>> {
        match mode {
            CollabMode::None => Ok(None),
            CollabMode::Host(addr) => Self::host(&addr, initial_text).await.map(Some),
            CollabMode::Join(url) => Self::join(&url, initial_text).await.map(Some),
            CollabMode::Room { relay_url, room } => {
                let effective_relay = relay_url.unwrap_or_else(|| default_relay.to_string());
                Self::join_room(&effective_relay, &room, initial_text)
                    .await
                    .map(Some)
            }
        }
    }

    /// Starts an embedded WebSocket relay on `bind_addr` and seeds the authoritative CRDT text.
    pub async fn host(bind_addr: &str, initial_text: &str) -> Result<Self> {
        let listener = TcpListener::bind(bind_addr)
            .await
            .with_context(|| format!("Failed to bind collab host on {}", bind_addr))?;
        let local_addr = listener.local_addr()?;
        let (bcast_tx, _) = broadcast::channel::<String>(256);

        let relay_tx = bcast_tx.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let tx = relay_tx.clone();
                let rx = relay_tx.subscribe();
                tokio::spawn(handle_relay_client(stream, tx, rx));
            }
        });

        let local_url = format!("ws://127.0.0.1:{}", local_addr.port());
        let mut session = Self::connect(&local_url, Some(initial_text)).await?;
        session.endpoint_label = format!("Hosting {}", local_addr);
        session.invite_cmd = format!("agda-hott-studio --gui --join ws://{}", local_addr);
        Ok(session)
    }

    /// Connects to a named room on a WebSocket relay (`ws://` or `wss://`).
    /// Only seeds initial text if the room is empty (via handshake); never duplicates on join.
    pub async fn join_room(relay_url: &str, room: &str, initial_text: &str) -> Result<Self> {
        let base = relay_url.trim_end_matches('/');
        let clean_room = room.trim_matches('/');
        let full_url = format!("{}/room/{}", base, clean_room);
        let mut session = Self::connect(&full_url, Some(initial_text)).await?;
        session.endpoint_label = format!("Room '{}' ({})", clean_room, base);
        session.invite_cmd = format!(
            "agda-hott-studio --gui --relay {} --room {}",
            base, clean_room
        );
        Ok(session)
    }

    /// Joins an existing host directly (`ws://` or `wss://`) without re-inserting `initial_text`.
    pub async fn join(ws_url: &str, _initial_text: &str) -> Result<Self> {
        Self::connect(ws_url, None).await
    }

    async fn connect(ws_url: &str, seed_text: Option<&str>) -> Result<Self> {
        let (ws_stream, _) = connect_async(ws_url)
            .await
            .with_context(|| format!("Failed to connect to collab session at {}", ws_url))?;

        let peer_id = generate_peer_id();
        let peer_name = std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| format!("Peer-{:04x}", peer_id & 0xFFFF));
        let peer_color = palette_for_peer(peer_id);

        let doc = Doc::new();
        let (out_tx, mut out_rx) = mpsc::unbounded_channel::<CollabMsg>();
        let (in_tx, in_rx) = mpsc::unbounded_channel::<CollabMsg>();
        let (mut ws_sink, mut ws_source) = ws_stream.split();

        // Outbound sender task
        tokio::spawn(async move {
            while let Some(msg) = out_rx.recv().await {
                if let Ok(json) = serde_json::to_string(&msg) {
                    if ws_sink.send(Message::Text(json.into())).await.is_err() {
                        break;
                    }
                }
            }
        });

        tokio::spawn(async move {
            while let Some(Ok(Message::Text(raw))) = ws_source.next().await {
                if let Ok(msg) = serde_json::from_str::<CollabMsg>(&raw) {
                    if in_tx.send(msg).is_err() {
                        break;
                    }
                }
            }
            let _ = in_tx.send(CollabMsg::Disconnected("Relay connection closed".into()));
        });

        // Announce presence and request state from any existing peers first
        let _ = out_tx.send(CollabMsg::Hello {
            peer_id,
            name: peer_name.clone(),
            color: peer_color,
        });
        let sv = doc.transact().state_vector().encode_v1();
        let _ = out_tx.send(CollabMsg::SyncStep1 {
            peer_id,
            state_vector: sv,
        });

        Ok(Self {
            peer_id,
            peer_name,
            peer_color,
            endpoint_label: format!("Connected to {}", ws_url),
            invite_cmd: format!("agda-hott-studio --gui --join {}", ws_url),
            connected: true,
            doc,
            seed_pending: seed_text.filter(|s| !s.is_empty()).map(str::to_owned),
            joined_at: Instant::now(),
            out_tx,
            rx: in_rx,
            peers: HashMap::new(),
        })
    }

    /// Deterministically seeds initial text only if no peer synced within `SEED_GRACE_PERIOD`
    /// and this peer holds the lowest `peer_id` among connected peers.
    pub fn maybe_seed_initial(&mut self) {
        if self.joined_at.elapsed() < SEED_GRACE_PERIOD {
            return;
        }
        let Some(seed) = self.seed_pending.take() else {
            return;
        };
        if !self.peers.keys().all(|&other_id| self.peer_id <= other_id) {
            return;
        }

        let text_ref = self.doc.get_or_insert_text(BUFFER_KEY);
        if text_ref.get_string(&self.doc.transact()).is_empty() {
            let update = {
                let mut txn = self.doc.transact_mut();
                text_ref.insert(&mut txn, 0, &seed);
                txn.encode_update_v1()
            };
            let _ = self.out_tx.send(CollabMsg::SyncUpdate {
                peer_id: self.peer_id,
                update,
            });
        }
    }

    /// Applies a remote `yrs` update on the UI thread and returns the merged document string.
    pub fn apply_remote_update(&mut self, update_bytes: &[u8]) -> Option<String> {
        let upd = Update::decode_v1(update_bytes).ok()?;
        self.seed_pending = None;
        let text_ref = self.doc.get_or_insert_text(BUFFER_KEY);
        {
            let mut txn = self.doc.transact_mut();
            txn.apply_update(upd).ok()?;
        }
        Some(text_ref.get_string(&self.doc.transact()))
    }

    pub fn reply_sync_step1(&self, state_vector: &[u8]) {
        if let Ok(sv) = StateVector::decode_v1(state_vector) {
            let diff = self.doc.transact().encode_diff_v1(&sv);
            let _ = self.out_tx.send(CollabMsg::SyncUpdate {
                peer_id: self.peer_id,
                update: diff,
            });
        }
    }

    pub fn send_sync_step1(&self) {
        let sv = self.doc.transact().state_vector().encode_v1();
        let _ = self.out_tx.send(CollabMsg::SyncStep1 {
            peer_id: self.peer_id,
            state_vector: sv,
        });
    }

    /// Computes a minimal UTF-8 `char`-aligned diff against `self.doc` on the UI thread.
    pub fn broadcast_local_text(&self, new_text: &str) {
        let text_ref = self.doc.get_or_insert_text(BUFFER_KEY);
        let current = text_ref.get_string(&self.doc.transact());
        let Some((prefix_bytes, del_len, inserted)) = utf8_char_diff(&current, new_text) else {
            return;
        };

        let update = {
            let mut txn = self.doc.transact_mut();
            if del_len > 0 {
                text_ref.remove_range(&mut txn, prefix_bytes, del_len);
            }
            if !inserted.is_empty() {
                text_ref.insert(&mut txn, prefix_bytes, inserted);
            }
            txn.encode_update_v1()
        };

        let _ = self.out_tx.send(CollabMsg::SyncUpdate {
            peer_id: self.peer_id,
            update,
        });
    }

    pub fn broadcast_cursor(&self, char_offset: usize, active_goal: Option<usize>) {
        let _ = self.out_tx.send(CollabMsg::CursorMove {
            peer_id: self.peer_id,
            char_offset,
            active_goal,
        });
    }

    pub fn broadcast_live_ink(&self, points: Vec<(f32, f32, f32)>) {
        let _ = self.out_tx.send(CollabMsg::LiveInk {
            peer_id: self.peer_id,
            points,
        });
    }

    pub fn broadcast_commit_stroke(&self, points: Vec<(f32, f32, f32)>) {
        let _ = self.out_tx.send(CollabMsg::CommitStroke {
            peer_id: self.peer_id,
            color: self.peer_color,
            points,
        });
    }

    pub fn broadcast_clear_pad(&self) {
        let _ = self.out_tx.send(CollabMsg::ClearPad {
            peer_id: self.peer_id,
        });
    }
}

/// Computes `(byte_offset, deleted_byte_len, inserted_slice)` aligned to UTF-8 scalar boundaries.
fn utf8_char_diff<'a>(old: &str, new: &'a str) -> Option<(u32, u32, &'a str)> {
    if old == new {
        return None;
    }

    let prefix_bytes: usize = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();

    let suffix_bytes: usize = old[prefix_bytes..]
        .chars()
        .rev()
        .zip(new[prefix_bytes..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum();

    let old_mid_end = old.len() - suffix_bytes;
    let new_mid_end = new.len() - suffix_bytes;

    let offset_u32 = u32::try_from(prefix_bytes).ok()?;
    let del_len_u32 = u32::try_from(old_mid_end - prefix_bytes).ok()?;
    let inserted = &new[prefix_bytes..new_mid_end];

    Some((offset_u32, del_len_u32, inserted))
}

async fn handle_relay_client(
    stream: TcpStream,
    bcast_tx: broadcast::Sender<String>,
    mut bcast_rx: broadcast::Receiver<String>,
) {
    let Ok(ws) = accept_async(stream).await else {
        return;
    };
    let (mut sink, mut source) = ws.split();

    loop {
        tokio::select! {
            incoming = source.next() => {
                match incoming {
                    Some(Ok(Message::Text(raw))) => {
                        let _ = bcast_tx.send(raw.to_string());
                    }
                    Some(Ok(_)) => {}
                    _ => break,
                }
            }
            outbound = bcast_rx.recv() => {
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
}

fn generate_peer_id() -> u64 {
    RandomState::new().hash_one(std::process::id())
}

fn palette_for_peer(peer_id: u64) -> [u8; 3] {
    const PALETTE: [[u8; 3]; 5] = [
        [203, 166, 247], // Lavender
        [249, 226, 175], // Peach
        [166, 227, 161], // Green
        [243, 139, 168], // Pink
        [137, 180, 250], // Blue
    ];
    PALETTE[(peer_id as usize) % PALETTE.len()]
}
