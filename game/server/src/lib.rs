//! Core room state for the RuneRooms server.
//!
//! Networking lives in `main.rs`; this module is pure logic so it can
//! be unit-tested without sockets.

use std::collections::HashMap;

use runerooms_shared::{ClientMsg, PlayerId, PlayerState, ServerMsg, Vec3};

/// Max chat message length accepted by the server.
pub const MAX_CHAT_LEN: usize = 240;
/// Max display-name length accepted by the server.
pub const MAX_NAME_LEN: usize = 24;

#[derive(Debug, Default)]
pub struct Room {
    next_id: PlayerId,
    players: HashMap<PlayerId, PlayerState>,
}

impl Room {
    pub fn new() -> Self {
        Room { next_id: 1, players: HashMap::new() }
    }

    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    pub fn players(&self) -> Vec<PlayerState> {
        let mut list: Vec<PlayerState> = self.players.values().cloned().collect();
        list.sort_by_key(|p| p.id);
        list
    }

    /// Add a player. Returns (new player's id, messages to broadcast).
    pub fn join(&mut self, raw_name: &str) -> (PlayerId, Vec<ServerMsg>) {
        let name = sanitize_name(raw_name);
        let id = self.next_id;
        self.next_id += 1;
        let player = PlayerState { id, name, pos: Vec3::ZERO, yaw: 0.0 };
        self.players.insert(id, player.clone());
        let welcome = ServerMsg::Welcome { id, players: self.players() };
        let joined = ServerMsg::PlayerJoined { player };
        (id, vec![welcome, joined])
    }

    /// Remove a player. Returns messages to broadcast.
    pub fn leave(&mut self, id: PlayerId) -> Vec<ServerMsg> {
        if self.players.remove(&id).is_some() {
            vec![ServerMsg::PlayerLeft { id }]
        } else {
            Vec::new()
        }
    }

    /// Handle one client message. Returns messages to broadcast.
    pub fn handle(&mut self, id: PlayerId, msg: ClientMsg) -> Vec<ServerMsg> {
        match msg {
            ClientMsg::Move { pos, yaw } => {
                if let Some(player) = self.players.get_mut(&id) {
                    player.pos = pos;
                    player.yaw = yaw;
                    vec![ServerMsg::PlayerMoved { id, pos, yaw }]
                } else {
                    Vec::new()
                }
            }
            ClientMsg::Chat { text } => {
                let text = text.trim();
                if text.is_empty() {
                    return Vec::new();
                }
                let text: String = text.chars().take(MAX_CHAT_LEN).collect();
                match self.players.get(&id) {
                    Some(player) => vec![ServerMsg::Chat {
                        from: id,
                        name: player.name.clone(),
                        text,
                    }],
                    None => Vec::new(),
                }
            }
            ClientMsg::Ping => vec![ServerMsg::Pong],
            ClientMsg::Join { .. } => Vec::new(), // join is handled at connect time
        }
    }
}

fn sanitize_name(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME_LEN)
        .collect();
    if cleaned.is_empty() {
        "guest".to_string()
    } else {
        cleaned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_assigns_ids_and_welcomes() {
        let mut room = Room::new();
        let (id1, msgs1) = room.join("smallrug");
        let (id2, _msgs2) = room.join("friend");
        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(room.player_count(), 2);
        match &msgs1[0] {
            ServerMsg::Welcome { id, players } => {
                assert_eq!(*id, 1);
                assert_eq!(players.len(), 1);
            }
            other => panic!("expected Welcome, got {other:?}"),
        }
    }

    #[test]
    fn move_updates_position() {
        let mut room = Room::new();
        let (id, _) = room.join("smallrug");
        let out = room.handle(id, ClientMsg::Move { pos: Vec3::new(3.0, 0.0, 4.0), yaw: 1.0 });
        assert_eq!(out.len(), 1);
        assert_eq!(room.players()[0].pos, Vec3::new(3.0, 0.0, 4.0));
    }

    #[test]
    fn chat_is_trimmed_and_capped() {
        let mut room = Room::new();
        let (id, _) = room.join("smallrug");
        let out = room.handle(id, ClientMsg::Chat { text: "  hello  ".to_string() });
        match &out[0] {
            ServerMsg::Chat { text, .. } => assert_eq!(text, "hello"),
            other => panic!("expected Chat, got {other:?}"),
        }
        let long = "x".repeat(MAX_CHAT_LEN + 50);
        let out = room.handle(id, ClientMsg::Chat { text: long });
        match &out[0] {
            ServerMsg::Chat { text, .. } => assert_eq!(text.chars().count(), MAX_CHAT_LEN),
            other => panic!("expected Chat, got {other:?}"),
        }
    }

    #[test]
    fn leave_removes_player() {
        let mut room = Room::new();
        let (id, _) = room.join("smallrug");
        let out = room.leave(id);
        assert_eq!(room.player_count(), 0);
        assert_eq!(out, vec![ServerMsg::PlayerLeft { id }]);
        assert!(room.leave(id).is_empty());
    }

    #[test]
    fn empty_name_becomes_guest() {
        let mut room = Room::new();
        room.join("   ");
        assert_eq!(room.players()[0].name, "guest");
    }
}
