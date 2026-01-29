use rustcraft::network::{Server, DEFAULT_PORT};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    env_logger::init();

    let port = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_PORT);

    log::info!("Starting RustCraft dedicated server on port {}...", port);
    log::info!("Players can connect with the M key in-game");

    let server = Server::new();
    server.run(port).await?;

    Ok(())
}
