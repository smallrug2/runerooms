//! RuneRooms prototype client (screen mode).
//!
//! - WASD to move, mouse to look, Enter to chat.
//! - Connects to a RuneRooms server (default 127.0.0.1:7777).
//!   Override with RUNEROOMS_ADDR=host:port and RUNEROOMS_NAME=yourname.
//!
//! Run with: cargo run -p runerooms-client

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use macroquad::prelude::*;
use runerooms_shared::{decode, encode, ClientMsg, PlayerId, PlayerState, ServerMsg, Vec3};

const MOVE_SEND_INTERVAL: Duration = Duration::from_millis(50);
const ROOM_HALF: f32 = 14.0;

fn window_conf() -> Conf {
    Conf {
        window_title: "RuneRooms (prototype)".to_string(),
        window_width: 1100,
        window_height: 700,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let addr = std::env::var("RUNEROOMS_ADDR").unwrap_or_else(|_| "127.0.0.1:7777".to_string());
    let name = std::env::var("RUNEROOMS_NAME").unwrap_or_else(|_| "smallrug".to_string());

    let (net_tx, net_rx) = connect(&addr, &name);
    let connected = net_tx.is_some();

    let mut my_id: Option<PlayerId> = None;
    let mut players: HashMap<PlayerId, PlayerState> = HashMap::new();
    let mut chat_log: Vec<String> = vec!["Welcome to RuneRooms (prototype)".to_string()];
    let mut chat_input = String::new();
    let mut chatting = false;

    let mut pos = Vec3::ZERO;
    let mut yaw: f32 = 0.0;
    let mut pitch: f32 = -0.25;
    let mut last_sent = Instant::now();
    let mut last_mouse = mouse_position();

    loop {
        // --- network in ---
        if let Some(rx) = &net_rx {
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    ServerMsg::Welcome { id, players: list } => {
                        my_id = Some(id);
                        for p in list {
                            players.insert(p.id, p);
                        }
                        chat_log.push(format!("Connected as player {id}"));
                    }
                    ServerMsg::PlayerJoined { player } => {
                        chat_log.push(format!("{} joined", player.name));
                        players.insert(player.id, player);
                    }
                    ServerMsg::PlayerLeft { id } => {
                        if let Some(p) = players.remove(&id) {
                            chat_log.push(format!("{} left", p.name));
                        }
                    }
                    ServerMsg::PlayerMoved { id, pos: p, yaw: y } => {
                        if let Some(player) = players.get_mut(&id) {
                            player.pos = p;
                            player.yaw = y;
                        }
                    }
                    ServerMsg::Chat { name, text, .. } => {
                        chat_log.push(format!("{name}: {text}"));
                    }
                    ServerMsg::Pong => {}
                }
            }
        }
        if chat_log.len() > 8 {
            chat_log.drain(0..chat_log.len() - 8);
        }

        // --- input ---
        let dt = get_frame_time().min(0.05);
        if is_key_pressed(KeyCode::Enter) {
            if chatting {
                let text = chat_input.trim().to_string();
                if !text.is_empty() {
                    if let Some(tx) = &net_tx {
                        let _ = tx.send(ClientMsg::Chat { text: text.clone() });
                    }
                    if !connected {
                        chat_log.push(format!("{name}: {text}"));
                    }
                }
                chat_input.clear();
                chatting = false;
            } else {
                chatting = true;
            }
        }
        if chatting {
            while let Some(c) = get_char_pressed() {
                if !c.is_control() && chat_input.chars().count() < 240 {
                    chat_input.push(c);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                chat_input.pop();
            }
            if is_key_pressed(KeyCode::Escape) {
                chatting = false;
                chat_input.clear();
            }
        } else {
            // Mouse look.
            let mouse = mouse_position();
            let dx = mouse.0 - last_mouse.0;
            let dy = mouse.1 - last_mouse.1;
            last_mouse = mouse;
            yaw -= dx * 0.004;
            pitch = (pitch - dy * 0.004).clamp(-1.2, 1.2);

            // WASD movement relative to facing.
            let speed = 6.0;
            let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
            let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
            let mut moved = false;
            if is_key_down(KeyCode::W) {
                pos.x += forward.x * speed * dt;
                pos.z += forward.z * speed * dt;
                moved = true;
            }
            if is_key_down(KeyCode::S) {
                pos.x -= forward.x * speed * dt;
                pos.z -= forward.z * speed * dt;
                moved = true;
            }
            if is_key_down(KeyCode::A) {
                pos.x -= right.x * speed * dt;
                pos.z -= right.z * speed * dt;
                moved = true;
            }
            if is_key_down(KeyCode::D) {
                pos.x += right.x * speed * dt;
                pos.z += right.z * speed * dt;
                moved = true;
            }
            pos.x = pos.x.clamp(-ROOM_HALF + 0.5, ROOM_HALF - 0.5);
            pos.z = pos.z.clamp(-ROOM_HALF + 0.5, ROOM_HALF - 0.5);

            if moved && last_sent.elapsed() >= MOVE_SEND_INTERVAL {
                if let Some(tx) = &net_tx {
                    let _ = tx.send(ClientMsg::Move { pos, yaw });
                }
                last_sent = Instant::now();
            }
        }

        // --- render 3D ---
        clear_background(Color::from_rgba(16, 12, 28, 255));
        let cam_pos = vec3(pos.x, 1.7, pos.z);
        let look = vec3(
            pos.x - yaw.sin() * pitch.cos(),
            1.7 + pitch.sin(),
            pos.z - yaw.cos() * pitch.cos(),
        );
        set_camera(&Camera3D {
            position: cam_pos,
            target: look,
            up: vec3(0.0, 1.0, 0.0),
            ..Default::default()
        });

        // Floor and a simple hub room made of boxes (original placeholder art).
        draw_grid(28, 1.0, Color::from_rgba(70, 55, 120, 255), Color::from_rgba(45, 35, 85, 255));
        draw_cube(vec3(0.0, 0.5, -6.0), vec3(4.0, 1.0, 1.0), None, Color::from_rgba(120, 85, 200, 255));
        draw_cube(vec3(-6.0, 0.5, 4.0), vec3(1.0, 1.0, 4.0), None, Color::from_rgba(80, 180, 160, 255));
        draw_cube(vec3(6.0, 1.0, 5.0), vec3(2.0, 2.0, 2.0), None, Color::from_rgba(200, 120, 90, 255));
        draw_cube_wires(vec3(0.0, 2.0, 0.0), vec3(28.0, 4.0, 28.0), Color::from_rgba(90, 70, 160, 255));

        // Other players as simple avatar cubes.
        for player in players.values() {
            if Some(player.id) == my_id {
                continue;
            }
            draw_cube(
                vec3(player.pos.x, 0.9, player.pos.z),
                vec3(0.7, 1.8, 0.7),
                None,
                Color::from_rgba(240, 200, 90, 255),
            );
            draw_cube_wires(
                vec3(player.pos.x, 0.9, player.pos.z),
                vec3(0.7, 1.8, 0.7),
                BLACK,
            );
        }

        // --- render 2D overlay ---
        set_default_camera();
        draw_rectangle(8.0, 8.0, 430.0, 210.0, Color::from_rgba(0, 0, 0, 140));
        draw_text("RuneRooms prototype", 16.0, 32.0, 24.0, WHITE);
        let status = if connected {
            format!("Server: {addr}  Players: {}", players.len())
        } else {
            "Offline mode (server not reachable)".to_string()
        };
        draw_text(&status, 16.0, 56.0, 18.0, LIGHTGRAY);
        for (i, line) in chat_log.iter().enumerate() {
            draw_text(line, 16.0, 84.0 + i as f32 * 18.0, 17.0, WHITE);
        }
        if chatting {
            draw_rectangle(8.0, screen_height() - 44.0, screen_width() - 16.0, 34.0, Color::from_rgba(0, 0, 0, 180));
            draw_text(&format!("> {chat_input}"), 16.0, screen_height() - 20.0, 20.0, YELLOW);
        } else {
            draw_text("WASD move · mouse look · Enter chat", 16.0, screen_height() - 16.0, 18.0, LIGHTGRAY);
        }

        next_frame().await;
    }
}

/// Connect to the server and spawn reader/writer threads.
/// Returns (None, None) when the server is unreachable (offline mode).
fn connect(addr: &str, name: &str) -> (Option<Sender<ClientMsg>>, Option<Receiver<ServerMsg>>) {
    let Ok(stream) = TcpStream::connect(addr) else {
        return (None, None);
    };
    let _ = stream.set_nodelay(true);
    let Ok(mut write_stream) = stream.try_clone() else {
        return (None, None);
    };

    // Send Join immediately.
    let join = encode(&ClientMsg::Join { name: name.to_string() });
    if writeln!(write_stream, "{join}").is_err() {
        return (None, None);
    }

    let (out_tx, out_rx) = channel::<ClientMsg>();
    thread::spawn(move || {
        while let Ok(msg) = out_rx.recv() {
            if writeln!(write_stream, "{}", encode(&msg)).is_err() {
                break;
            }
        }
    });

    let (in_tx, in_rx) = channel::<ServerMsg>();
    thread::spawn(move || {
        let reader = BufReader::new(stream);
        for line in reader.lines() {
            let Ok(line) = line else { break };
            if let Ok(msg) = decode::<ServerMsg>(&line) {
                if in_tx.send(msg).is_err() {
                    break;
                }
            }
        }
    });

    (Some(out_tx), Some(in_rx))
}
