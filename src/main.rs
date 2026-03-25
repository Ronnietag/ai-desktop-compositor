//! AI Desktop Compositor - Main Entry Point
//!
//! An AI-driven Wayland compositor using wlroots.
//! Exposes window management via MCP to the Python MCP Server.

mod compositor;
mod mcp;

use anyhow::Result;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    info!("AI Desktop Compositor v{}", env!("CARGO_PKG_VERSION"));

    // Get compositor auth key
    let auth_key = std::env::var("COMPOSITOR_MCP_KEY")
        .expect("COMPOSITOR_MCP_KEY environment variable must be set");

    info!("MCP Server will listen on 127.0.0.1:8765");

    // In production, this would initialize wlroots and start the compositor
    // For now, we just spawn the MCP server
    info!("Note: Full wlroots integration is stubbed for development");
    info!("Run 'cargo run --bin compositor-mcp-server' to test MCP server");

    // Keep running
    tokio::signal::ctrl_c().await?;

    Ok(())
}
