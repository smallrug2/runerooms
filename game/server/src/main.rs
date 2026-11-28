//! RuneRooms prototype server.
//!
//! Listens on TCP, one JSON message per line. Run with:
//!   cargo run -p runerooms-server
//! Optional port: RUNEROOMS_PORT=7777 cargo run -p runerooms-server

use std::collections::HashMap;
use std::sync::Arc;

use runerooms_server::Room;
use runerooms_shared::{decode, encode, ClientMsg, PlayerId, ServerMsg, DEFAULT_PORT};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, Mutex};

type Outbox = mpsc::UnboundedSender<String>;

struct ServerState {
    room: Room,
    outboxes: HashMap<PlayerId, Outbox>,
}

impl ServerState {
    /// Send a message to one player.
    fn send_to(&self, id: PlayerId, msg: &ServerMsg) {
        if let Some(tx) = self.outboxes.get(&id) {
            let _ = tx.send(encode(msg));
        }
    }

    /// Send a message to every connected player.
    fn broadcast(&self, msg: &ServerMsg) {
        let line = encode(msg);
        for tx in self.outboxes.values() {
            let _ = tx.send(line.clone());
        }
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port: u16 = std::env::var("RUNEROOMS_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let listener = TcpListener::bind(("0.0.0.0", port)).await?;
    println!("RuneRooms server listening on 0.0.0.0:{port}");

    let state = Arc::new(Mutex::new(ServerState {
        room: Room::new(),
        outboxes: HashMap::new(),
    }));

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("connection from {addr}");
        let state = Arc::clone(&state);
        tokio::spawn(async move {
            if let Err(e) = handle_client(socket, state).await {
                eprintln!("client error: {e}");
            }
        });
    }
}

async fn handle_client(socket: TcpStream, state: Arc<Mutex<ServerState>>) -> std::io::Result<()> {
    let (read_half, mut write_half) = socket.into_split();
    let mut lines = BufReader::new(read_half).lines();

    // First message must be Join.
    let first = match lines.next_line().await? {
        Some(line) => line,
        None => return Ok(()),
    };
    let name = match decode::<ClientMsg>(&first) {
        Ok(ClientMsg::Join { name }) => name,
        _ => return Ok(()),
    };

    let (tx, mut rx) = mpsc::unbounded_channel::<String>();
    let my_id = {
        let mut st = state.lock().await;
        let (id, msgs) = st.room.join(&name);
        st.outboxes.insert(id, tx);
        // Welcome goes only to the new player; PlayerJoined goes to everyone.
        for msg in &msgs {
            match msg {
                ServerMsg::Welcome { .. } => st.send_to(id, msg),
                _ => st.broadcast(msg),
            }
        }
        println!("player {id} ({name}) joined; {} online", st.room.player_count());
        id
    };

    // Writer task: forward outbox lines to the socket.
    let writer = tokio::spawn(async move {
        while let Some(line) = rx.recv().await {
            if write_half.write_all(line.as_bytes()).await.is_err() {
                break;
            }
            if write_half.write_all(b"\n").await.is_err() {
                break;
            }
        }
    });

    // Reader loop.
    while let Some(line) = lines.next_line().await? {
        let Ok(msg) = decode::<ClientMsg>(&line) else { continue };
        let mut st = state.lock().await;
        let out = st.room.handle(my_id, msg);
        for msg in &out {
            match msg {
                ServerMsg::Pong => st.send_to(my_id, msg),
                _ => st.broadcast(msg),
            }
        }
    }

    // Disconnect cleanup.
    {
        let mut st = state.lock().await;
        st.outboxes.remove(&my_id);
        for msg in st.room.leave(my_id) {
            st.broadcast(&msg);
        }
        println!("player {my_id} left; {} online", st.room.player_count());
    }
    writer.abort();
    Ok(())
}
