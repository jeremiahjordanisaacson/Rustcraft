use crate::network::{Client, NetworkEvent, PlayerId};
use glam::Vec3;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct RemotePlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

pub struct MultiplayerManager {
    runtime: Runtime,
    client: Option<Arc<RwLock<Client>>>,
    pub is_connected: bool,
    pub local_player_id: Option<PlayerId>,
    pub remote_players: HashMap<PlayerId, RemotePlayerInfo>,
    pending_events: Vec<NetworkEvent>,
    last_sent_position: Vec3,
    last_sent_yaw: f32,
    position_send_timer: f32,
}

impl MultiplayerManager {
    pub fn new() -> Self {
        let runtime = Runtime::new().expect("Failed to create tokio runtime");
        Self {
            runtime,
            client: None,
            is_connected: false,
            local_player_id: None,
            remote_players: HashMap::new(),
            pending_events: Vec::new(),
            last_sent_position: Vec3::ZERO,
            last_sent_yaw: 0.0,
            position_send_timer: 0.0,
        }
    }

    pub fn connect(&mut self, address: &str, player_name: &str) -> Result<(), String> {
        let address = address.to_string();
        let player_name = player_name.to_string();
        let client = Arc::new(RwLock::new(Client::new()));
        let client_clone = client.clone();

        let result = self.runtime.block_on(async {
            let mut c = client_clone.write().await;
            c.connect(&address, &player_name).await
        });

        match result {
            Ok(()) => {
                let player_id = self.runtime.block_on(async {
                    client.read().await.player_id
                });
                self.local_player_id = player_id;
                self.is_connected = true;
                self.client = Some(client);
                log::info!("Connected to server, player ID: {:?}", player_id);
                Ok(())
            }
            Err(e) => {
                log::error!("Failed to connect: {}", e);
                Err(format!("Failed to connect: {}", e))
            }
        }
    }

    pub fn disconnect(&mut self) {
        if let Some(client) = &self.client {
            self.runtime.block_on(async {
                client.read().await.disconnect();
            });
        }
        self.client = None;
        self.is_connected = false;
        self.local_player_id = None;
        self.remote_players.clear();
        log::info!("Disconnected from server");
    }

    pub fn update(&mut self, delta_time: f32, player_position: Vec3, player_yaw: f32, player_pitch: f32) {
        if !self.is_connected {
            return;
        }

        let Some(client) = &self.client else {
            return;
        };

        // Check connection status
        let connected = self.runtime.block_on(async {
            client.read().await.is_connected().await
        });

        if !connected {
            self.is_connected = false;
            self.client = None;
            self.remote_players.clear();
            log::info!("Lost connection to server");
            return;
        }

        // Send position updates (throttled to ~20 times per second)
        self.position_send_timer += delta_time;
        let pos_changed = (player_position - self.last_sent_position).length() > 0.01
            || (player_yaw - self.last_sent_yaw).abs() > 0.01;

        if self.position_send_timer >= 0.05 && pos_changed {
            self.runtime.block_on(async {
                client.read().await.send_position(
                    [player_position.x, player_position.y, player_position.z],
                    player_yaw,
                    player_pitch,
                );
            });
            self.last_sent_position = player_position;
            self.last_sent_yaw = player_yaw;
            self.position_send_timer = 0.0;
        }

        // Get events from the network
        let events = self.runtime.block_on(async {
            client.read().await.take_events().await
        });

        // Process events
        for event in events {
            match event {
                NetworkEvent::PlayerJoined { player_id, name } => {
                    if Some(player_id) != self.local_player_id {
                        log::info!("Player {} ({}) joined", name, player_id);
                        self.remote_players.insert(player_id, RemotePlayerInfo {
                            id: player_id,
                            name,
                            position: Vec3::new(0.0, 80.0, 0.0),
                            yaw: 0.0,
                            pitch: 0.0,
                        });
                    }
                }
                NetworkEvent::PlayerLeft { player_id } => {
                    if let Some(player) = self.remote_players.remove(&player_id) {
                        log::info!("Player {} ({}) left", player.name, player_id);
                    }
                }
                NetworkEvent::PlayerMoved { player_id, position, yaw, pitch } => {
                    if Some(player_id) != self.local_player_id {
                        if let Some(player) = self.remote_players.get_mut(&player_id) {
                            player.position = Vec3::from_array(position);
                            player.yaw = yaw;
                            player.pitch = pitch;
                        }
                    }
                }
                NetworkEvent::BlockChanged { position, block_type } => {
                    self.pending_events.push(NetworkEvent::BlockChanged { position, block_type });
                }
                NetworkEvent::ChatReceived { player_id, name, message } => {
                    log::info!("[CHAT] {}: {}", name, message);
                }
                NetworkEvent::Disconnected => {
                    log::info!("Disconnected from server");
                    self.is_connected = false;
                }
                _ => {}
            }
        }
    }

    pub fn send_block_break(&self, position: [i32; 3]) {
        if let Some(client) = &self.client {
            self.runtime.block_on(async {
                client.read().await.send_block_break(position);
            });
        }
    }

    pub fn send_block_place(&self, position: [i32; 3], block_type: u8) {
        if let Some(client) = &self.client {
            self.runtime.block_on(async {
                client.read().await.send_block_place(position, block_type);
            });
        }
    }

    pub fn take_block_events(&mut self) -> Vec<NetworkEvent> {
        std::mem::take(&mut self.pending_events)
    }
}

impl Default for MultiplayerManager {
    fn default() -> Self {
        Self::new()
    }
}
