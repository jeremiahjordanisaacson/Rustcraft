use rustcraft::engine::Engine;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    log::info!("Starting RustCraft...");

    pollster::block_on(run())
}

async fn run() -> Result<(), Box<dyn Error>> {
    let engine = Engine::new().await?;
    engine.run();
    Ok(())
}
