//! Shared network protocol for RuneRooms.
//!
//! Messages are newline-delimited JSON over TCP for the prototype.
//! This crate is used by both the server and the client so the wire
//! format can never drift between them.

use serde::{Deserialize, Serialize};

pub type PlayerId = u64;

/// Default server port for the prototype.
pub const DEFAULT_PORT: u16 = 7777;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };

    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    pub id: PlayerId,
    pub name: String,
    pub pos: Vec3,
    pub yaw: f32,
}

/// Messages sent from a client to the server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    Join { name: String },
    Move { pos: Vec3, yaw: f32 },
    Chat { text: String },
    Ping,
}

/// Messages sent from the server to clients.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome { id: PlayerId, players: Vec<PlayerState> },
    PlayerJoined { player: PlayerState },
    PlayerLeft { id: PlayerId },
    PlayerMoved { id: PlayerId, pos: Vec3, yaw: f32 },
    Chat { from: PlayerId, name: String, text: String },
    Pong,
}

/// Encode a message as one JSON line (no trailing newline).
pub fn encode<T: Serialize>(msg: &T) -> String {
    serde_json::to_string(msg).expect("protocol messages always serialize")
}

/// Decode one JSON line.
pub fn decode<T: for<'de> Deserialize<'de>>(line: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_join_round_trips() {
        let msg = ClientMsg::Join { name: "smallrug".to_string() };
        let line = encode(&msg);
        let back: ClientMsg = decode(&line).unwrap();
        assert_eq!(msg, back);
    }

    #[test]
    fn server_welcome_round_trips() {
        let msg = ServerMsg::Welcome {
            id: 7,
            players: vec![PlayerState {
                id: 7,
                name: "smallrug".to_string(),
                pos: Vec3::new(1.0, 0.0, -2.0),
                yaw: 0.5,
            }],
        };
        let line = encode(&msg);
        let back: ServerMsg = decode(&line).unwrap();
        assert_eq!(msg, back);
    }

    #[test]
    fn chat_text_survives_unicode() {
        let msg = ClientMsg::Chat { text: "ᛊᚹᛟᚱᛞ hi!".to_string() };
        let back: ClientMsg = decode(&encode(&msg)).unwrap();
        assert_eq!(msg, back);
    }
}
