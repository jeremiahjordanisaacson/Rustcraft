use crate::network::{ClientMessage, PlayerId, ServerMessage};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{mpsc, RwLock};

/// Other player's visible state
#[derive(Debug, Clone)]
pub struct RemotePlayer {
    pub id: PlayerId,
    pub name: String,
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

/// Queued events from the server
#[derive(Debug, Clone)]
pub enum NetworkEvent {
    Connected { player_id: PlayerId },
    PlayerJoined { player_id: PlayerId, name: String },
    PlayerLeft { player_id: PlayerId },
    PlayerMoved { player_id: PlayerId, position: [f32; 3], yaw: f32, pitch: f32 },
    BlockChanged { position: [i32; 3], block_type: u8 },
    ChatReceived { player_id: PlayerId, name: String, message: String },
    Disconnected,
}

/// Network client for connecting to a server
pub struct Client {
    pub player_id: Option<PlayerId>,
    pub remote_players: Arc<RwLock<HashMap<PlayerId, RemotePlayer>>>,
    pub events: Arc<RwLock<Vec<NetworkEvent>>>,
    send_tx: Option<mpsc::Sender<ClientMessage>>,
    connected: Arc<RwLock<bool>>,
}

impl Client {
    pub fn new() -> Self {
        Self {
            player_id: None,
            remote_players: Arc::new(RwLock::new(HashMap::new())),
            events: Arc::new(RwLock::new(Vec::new())),
            send_tx: None,
            connected: Arc::new(RwLock::new(false)),
        }
    }

    /// Connect to a server
    pub async fn connect(&mut self, address: &str, player_name: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let socket = TcpStream::connect(address).await?;
        log::info!("Connected to server at {}", address);

        let (mut read_half, mut write_half) = socket.into_split();

        // Send connect message
        let connect_msg = ClientMessage::Connect { name: player_name.to_string() };
        let data = bincode::serialize(&connect_msg)?;
        write_half.write_all(&data).await?;

        // Wait for connected response
        let mut buffer = vec![0u8; 4096];
        let n = read_half.read(&mut buffer).await?;
        let response: ServerMessage = bincode::deserialize(&buffer[..n])?;

        let player_id = match response {
            ServerMessage::Connected { player_id } => player_id,
            _ => return Err("Expected Connected message".into()),
        };

        self.player_id = Some(player_id);
        *self.connected.write().await = true;
        log::info!("Assigned player ID: {}", player_id);

        // Create channel for sending messages
        let (send_tx, mut send_rx) = mpsc::channel::<ClientMessage>(100);
        self.send_tx = Some(send_tx);

        // Spawn write task
        tokio::spawn(async move {
            while let Some(msg) = send_rx.recv().await {
                if let Ok(data) = bincode::serialize(&msg) {
                    if write_half.write_all(&data).await.is_err() {
                        break;
                    }
                }
            }
        });

        // Spawn read task
        let events = self.events.clone();
        let remote_players = self.remote_players.clone();
        let connected = self.connected.clone();

        tokio::spawn(async move {
            let mut buffer = vec![0u8; 4096];
            loop {
                let n = match read_half.read(&mut buffer).await {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(_) => break,
                };

                let msg: ServerMessage = match bincode::deserialize(&buffer[..n]) {
                    Ok(m) => m,
                    Err(_) => continue,
                };

                match msg {
                    ServerMessage::PlayerJoined { player_id, name } => {
                        let player = RemotePlayer {
                            id: player_id,
                            name: name.clone(),
                            position: [0.0, 80.0, 0.0],
                            yaw: 0.0,
                            pitch: 0.0,
                        };
                        remote_players.write().await.insert(player_id, player);
                        events.write().await.push(NetworkEvent::PlayerJoined { player_id, name });
                    }
                    ServerMessage::PlayerLeft { player_id } => {
                        remote_players.write().await.remove(&player_id);
                        events.write().await.push(NetworkEvent::PlayerLeft { player_id });
                    }
                    ServerMessage::PlayerUpdate { player_id, position, yaw, pitch } => {
                        if let Some(player) = remote_players.write().await.get_mut(&player_id) {
                            player.position = position;
                            player.yaw = yaw;
                            player.pitch = pitch;
                        }
                        events.write().await.push(NetworkEvent::PlayerMoved { player_id, position, yaw, pitch });
                    }
                    ServerMessage::BlockChange { position, block_type } => {
                        events.write().await.push(NetworkEvent::BlockChanged { position, block_type });
                    }
                    ServerMessage::Chat { player_id, name, message } => {
                        events.write().await.push(NetworkEvent::ChatReceived { player_id, name, message });
                    }
                    ServerMessage::ServerShutdown => {
                        events.write().await.push(NetworkEvent::Disconnected);
                        break;
                    }
                    _ => {}
                }
            }

            *connected.write().await = false;
            events.write().await.push(NetworkEvent::Disconnected);
        });

        Ok(())
    }

    /// Send player position update
    pub fn send_position(&self, position: [f32; 3], yaw: f32, pitch: f32) {
        if let Some(tx) = &self.send_tx {
            let _ = tx.try_send(ClientMessage::PlayerUpdate { position, yaw, pitch });
        }
    }

    /// Send block break
    pub fn send_block_break(&self, position: [i32; 3]) {
        if let Some(tx) = &self.send_tx {
            let _ = tx.try_send(ClientMessage::BlockBreak { position });
        }
    }

    /// Send block place
    pub fn send_block_place(&self, position: [i32; 3], block_type: u8) {
        if let Some(tx) = &self.send_tx {
            let _ = tx.try_send(ClientMessage::BlockPlace { position, block_type });
        }
    }

    /// Take queued events
    pub async fn take_events(&self) -> Vec<NetworkEvent> {
        std::mem::take(&mut *self.events.write().await)
    }

    /// Check if connected
    pub async fn is_connected(&self) -> bool {
        *self.connected.read().await
    }

    /// Disconnect from server
    pub fn disconnect(&self) {
        if let Some(tx) = &self.send_tx {
            let _ = tx.try_send(ClientMessage::Disconnect);
        }
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}
