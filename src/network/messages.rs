use serde::{Deserialize, Serialize};

/// Unique identifier for each connected player
pub type PlayerId = u32;

/// Messages sent from client to server
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMessage {
    /// Initial connection request with player name
    Connect { name: String },
    /// Player position and rotation update
    PlayerUpdate {
        position: [f32; 3],
        yaw: f32,
        pitch: f32,
    },
    /// Player broke a block
    BlockBreak { position: [i32; 3] },
    /// Player placed a block
    BlockPlace {
        position: [i32; 3],
        block_type: u8,
    },
    /// Chat message
    Chat { message: String },
    /// Player disconnecting
    Disconnect,
}

/// Messages sent from server to clients
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    /// Connection accepted with assigned player ID
    Connected { player_id: PlayerId },
    /// Another player joined
    PlayerJoined { player_id: PlayerId, name: String },
    /// Another player left
    PlayerLeft { player_id: PlayerId },
    /// Another player's position update
    PlayerUpdate {
        player_id: PlayerId,
        position: [f32; 3],
        yaw: f32,
        pitch: f32,
    },
    /// Block change (from any player)
    BlockChange {
        position: [i32; 3],
        block_type: u8,
    },
    /// Chat message from a player
    Chat {
        player_id: PlayerId,
        name: String,
        message: String,
    },
    /// Server is shutting down
    ServerShutdown,
}

/// Encode a message to bytes
pub fn encode_message<T: Serialize>(msg: &T) -> Result<Vec<u8>, bincode::Error> {
    bincode::serialize(msg)
}

/// Decode a message from bytes
pub fn decode_message<T: for<'de> Deserialize<'de>>(data: &[u8]) -> Result<T, bincode::Error> {
    bincode::deserialize(data)
}
