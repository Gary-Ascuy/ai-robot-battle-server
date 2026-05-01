//! Robot Battle Server
//!
//! Real-time battle server that manages robot connections and mobile clients.

mod protocol;
mod robot;

use tracing::{info, warn};
use tracing_subscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .init();

    info!("Robot Battle Server starting...");

    // Setup Ctrl+C handler for graceful shutdown
    let rt = tokio::runtime::Handle::current();
    ctrlc::set_handler(move || {
        warn!("Shutdown signal received");
        rt.spawn(async {
            // TODO: Graceful shutdown - stop all robots, close connections
            info!("Shutting down...");
            std::process::exit(0);
        });
    })
    .expect("Error setting Ctrl+C handler");

    // TODO: Initialize robot pool
    // TODO: Start WebSocket server
    // TODO: Start battle state engine
    // TODO: Start scheduler

    info!("Server started. Press Ctrl+C to stop.");

    // For now, just keep the server running
    tokio::signal::ctrl_c().await?;
    info!("Shutting down...");
    Ok(())
}
