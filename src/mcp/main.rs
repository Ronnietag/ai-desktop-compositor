//! MCP Server binary for AI Desktop Compositor
//!
//! This runs as a separate process, exposing window management
//! tools via MCP protocol to the Python MCP Server.

use std::sync::Arc;
use tokio::sync::Mutex;
use anyhow::Result;

use ai_desktop_compositor::mcp::{
    CompositorState,
    SharedState,
    tool_window_close,
    tool_window_list,
    tool_window_move,
    tool_window_resize,
    tool_screen_metadata,
    tool_screenshot,
};

const MCP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    env_logger::init();

    // Get auth key from environment
    let auth_key = std::env::var("COMPOSITOR_MCP_KEY")
        .expect("COMPOSITOR_MCP_KEY environment variable must be set");

    // Initialize shared state
    let state: SharedState = Arc::new(Mutex::new(CompositorState::new(auth_key)));

    // Bind to localhost only (security)
    let addr = "127.0.0.1:8765";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("MCP Server listening on {}", addr);
    println!("Auth: enabled (COMPOSITOR_MCP_KEY set)");
    println!("Note: Only accepts connections from localhost");

    loop {
        match listener.accept().await {
            Ok((stream, peer_addr)) => {
                // Security: only accept localhost connections
                if peer_addr.is_loopback() {
                    println!("Connection from {}", peer_addr);
                    let state = state.clone();
                    tokio::spawn(async move {
                        if let Err(e) = handle_connection(stream, state).await {
                            eprintln!("Connection error: {}", e);
                        }
                    });
                } else {
                    eprintln!("Rejected connection from non-localhost: {}", peer_addr);
                }
            }
            Err(e) => {
                eprintln!("Accept error: {}", e);
            }
        }
    }
}

async fn handle_connection(
    stream: tokio::net::TcpStream,
    state: SharedState,
) -> Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let mut buf = vec![0u8; 4096];
    let mut stream = stream;

    loop {
        let n = stream.read(&mut buf).await?;
        if n == 0 {
            break;
        }

        // Parse MCP request
        let request = match serde_json::from_slice::<McpRequest>(&buf[..n]) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("Failed to parse request: {}", e);
                continue;
            }
        };

        // Verify auth key
        {
            let state = state.lock().await;
            if request.auth_key != state.auth_key {
                let response = serde_json::json!({
                    "error": "Unauthorized",
                    "code": 401
                });
                stream.write_all(&serde_json::to_vec(&response)?).await?;
                continue;
            }
        }

        // Execute tool
        let response = match request.method.as_str() {
            "window_move" => {
                tool_window_move(&state, request.params).await
            }
            "window_resize" => {
                tool_window_resize(&state, request.params).await
            }
            "window_close" => {
                tool_window_close(&state, request.params).await
            }
            "window_list" => {
                tool_window_list(&state).await
            }
            "screen_metadata" => {
                tool_screen_metadata(&state).await
            }
            "screenshot" => {
                tool_screenshot(&state, request.params).await
            }
            _ => crate::mcp::ToolResult {
                success: false,
                message: format!("Unknown method: {}", request.method),
            },
        };

        let response = serde_json::json!({
            "jsonrpc": "2.0",
            "id": request.id,
            "result": response
        });

        stream.write_all(&serde_json::to_vec(&response)?).await?;
    }

    Ok(())
}

/// MCP request structure
#[derive(serde::Deserialize)]
struct McpRequest {
    id: usize,
    method: String,
    params: serde_json::Value,
    auth_key: String,
}
