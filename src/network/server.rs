use crate::network::{ClientMessage, PlayerId, ServerMessage};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, RwLock};

/// Connected player information
#[derive(Debug, Clone)]
pub struct PlayerInfo {
    pub id: PlayerId,
    pub name: String,
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

/// Game server that manages multiplayer connections
pub struct Server {
    players: Arc<RwLock<HashMap<PlayerId, PlayerInfo>>>,
    next_player_id: Arc<RwLock<PlayerId>>,
    broadcast_tx: broadcast::Sender<ServerMessage>,
}

impl Server {
    pub fn new() -> Self {
        let (broadcast_tx, _) = broadcast::channel(1000);
        Self {
            players: Arc::new(RwLock::new(HashMap::new())),
            next_player_id: Arc::new(RwLock::new(1)),
            broadcast_tx,
        }
    }

    /// Start the server on the default port
    pub async fn run(&self, port: u16) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let listener = TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
        log::info!("Server listening on port {}", port);

        loop {
            let (socket, addr) = listener.accept().await?;
            log::info!("New connection from {}", addr);

            let players = self.players.clone();
            let next_id = self.next_player_id.clone();
            let broadcast_tx = self.broadcast_tx.clone();

            tokio::spawn(async move {
                if let Err(e) = Self::handle_connection(socket, players, next_id, broadcast_tx).await {
                    log::error!("Connection error: {}", e);
                }
            });
        }
    }

    async fn handle_connection(
        mut socket: TcpStream,
        players: Arc<RwLock<HashMap<PlayerId, PlayerInfo>>>,
        next_id: Arc<RwLock<PlayerId>>,
        broadcast_tx: broadcast::Sender<ServerMessage>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut buffer = vec![0u8; 4096];
        let mut broadcast_rx = broadcast_tx.subscribe();

        // Wait for connect message
        let n = socket.read(&mut buffer).await?;
        if n == 0 {
            return Ok(());
        }

        let msg: ClientMessage = bincode::deserialize(&buffer[..n])?;
        let player_name = match msg {
            ClientMessage::Connect { name } => name,
            _ => return Err("Expected Connect message".into()),
        };

        // Assign player ID
        let player_id = {
            let mut id = next_id.write().await;
            let assigned = *id;
            *id += 1;
            assigned
        };

        // Create player info
        let player_info = PlayerInfo {
            id: player_id,
            name: player_name.clone(),
            position: [0.0, 80.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
        };

        // Add to players list
        {
            let mut players_lock = players.write().await;
            players_lock.insert(player_id, player_info.clone());
        }

        // Send connected message
        let response = ServerMessage::Connected { player_id };
        let data = bincode::serialize(&response)?;
        socket.write_all(&data).await?;

        // Broadcast player joined
        let join_msg = ServerMessage::PlayerJoined {
            player_id,
            name: player_name.clone(),
        };
        let _ = broadcast_tx.send(join_msg);

        log::info!("Player {} ({}) connected", player_name, player_id);

        // Main loop
        let (mut read_half, mut write_half) = socket.into_split();

        // Spawn task to forward broadcasts to this client
        let write_task = tokio::spawn(async move {
            while let Ok(msg) = broadcast_rx.recv().await {
                if let Ok(data) = bincode::serialize(&msg) {
                    if write_half.write_all(&data).await.is_err() {
                        break;
                    }
                }
            }
        });

        // Read messages from client
        loop {
            let n = match read_half.read(&mut buffer).await {
                Ok(0) => break,
                Ok(n) => n,
                Err(_) => break,
            };

            let msg: ClientMessage = match bincode::deserialize(&buffer[..n]) {
                Ok(m) => m,
                Err(_) => continue,
            };

            match msg {
                ClientMessage::PlayerUpdate { position, yaw, pitch } => {
                    // Update player position
                    {
                        let mut players_lock = players.write().await;
                        if let Some(info) = players_lock.get_mut(&player_id) {
                            info.position = position;
                            info.yaw = yaw;
                            info.pitch = pitch;
                        }
                    }
                    // Broadcast to other players
                    let _ = broadcast_tx.send(ServerMessage::PlayerUpdate {
                        player_id,
                        position,
                        yaw,
                        pitch,
                    });
                }
                ClientMessage::BlockBreak { position } => {
                    let _ = broadcast_tx.send(ServerMessage::BlockChange {
                        position,
                        block_type: 0, // Air
                    });
                }
                ClientMessage::BlockPlace { position, block_type } => {
                    let _ = broadcast_tx.send(ServerMessage::BlockChange {
                        position,
                        block_type,
                    });
                }
                ClientMessage::Chat { message } => {
                    let _ = broadcast_tx.send(ServerMessage::Chat {
                        player_id,
                        name: player_name.clone(),
                        message,
                    });
                }
                ClientMessage::Disconnect => break,
                _ => {}
            }
        }

        // Cleanup
        write_task.abort();
        {
            let mut players_lock = players.write().await;
            players_lock.remove(&player_id);
        }
        let _ = broadcast_tx.send(ServerMessage::PlayerLeft { player_id });
        log::info!("Player {} disconnected", player_id);

        Ok(())
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new()
    }
}
