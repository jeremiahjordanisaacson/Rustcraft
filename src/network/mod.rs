pub mod messages;
pub mod server;
pub mod client;
pub mod multiplayer;

pub use messages::*;
pub use server::Server;
pub use client::{Client, NetworkEvent};
pub use multiplayer::MultiplayerManager;

/// Default port for the game server
pub const DEFAULT_PORT: u16 = 25565;
