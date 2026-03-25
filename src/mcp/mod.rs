//! MCP Server for AI Desktop Compositor
//!
//! Exposes window management operations as MCP tools.

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

/// MCP tool definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
}

/// Tool execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub message: String,
}

/// Window handle for compositor operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowId(pub u32);

/// Window metadata (for screen awareness)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowMetadata {
    pub id: WindowId,
    pub title: String,
    pub app_id: Option<String>,  // e.g., "firefox", "gnome-terminal"
    pub geometry: Rectangle,
    pub is_focused: bool,
}

/// Rectangle geometry
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rectangle {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// Compositor state shared with MCP server
pub struct CompositorState {
    pub compositor_handle: Option<Box<dyn CompositorHandle>>,
    pub auth_key: String,
}

impl CompositorState {
    pub fn new(auth_key: String) -> Self {
        Self {
            compositor_handle: None,
            auth_key,
        }
    }
}

pub trait CompositorHandle: Send + Sync {
    fn window_move(&self, window_id: WindowId, x: i32, y: i32) -> anyhow::Result<()>;
    fn window_resize(&self, window_id: WindowId, width: u32, height: u32) -> anyhow::Result<()>;
    fn window_close(&self, window_id: WindowId) -> anyhow::Result<()>;
    fn window_minimize(&self, window_id: WindowId) -> anyhow::Result<()>;
    fn window_maximize(&self, window_id: WindowId) -> anyhow::Result<()>;
    fn window_list(&self) -> anyhow::Result<Vec<WindowMetadata>>;
    fn screenshot(&self, window_id: Option<WindowId>) -> anyhow::Result<Vec<u8>>;
    fn screen_metadata(&self) -> anyhow::Result<Vec<ScreenInfo>>;
}

/// Screen information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenInfo {
    pub id: String,
    pub name: String,
    pub is_primary: bool,
    pub geometry: Rectangle,
}

/// Shared state wrapper
pub type SharedState = Arc<Mutex<CompositorState>>;

// =============================================================================
// MCP Tools Implementation
// =============================================================================

/// Tool: Move a window to a new position
pub async fn tool_window_move(
    state: &SharedState,
    args: serde_json::Value,
) -> ToolResult {
    let state = state.lock().await;

    let window_id = match args.get("window_id").and_then(|v| v.as_u64()) {
        Some(id) => WindowId(id as u32),
        None => return ToolResult { success: false, message: "Missing 'window_id' parameter".to_string() },
    };

    let x = match args.get("x").and_then(|v| v.as_i64()) {
        Some(x) => x as i32,
        None => return ToolResult { success: false, message: "Missing 'x' parameter".to_string() },
    };

    let y = match args.get("y").and_then(|v| v.as_i64()) {
        Some(y) => y as i32,
        None => return ToolResult { success: false, message: "Missing 'y' parameter".to_string() },
    };

    if let Some(handle) = &state.compositor_handle {
        match handle.window_move(window_id, x, y) {
            Ok(()) => ToolResult { success: true, message: format!("Window {} moved to ({}, {})", window_id.0, x, y) },
            Err(e) => ToolResult { success: false, message: format!("Failed to move window: {}", e) },
        }
    } else {
        ToolResult { success: false, message: "Compositor not initialized".to_string() }
    }
}

/// Tool: Resize a window
pub async fn tool_window_resize(
    state: &SharedState,
    args: serde_json::Value,
) -> ToolResult {
    let state = state.lock().await;

    let window_id = match args.get("window_id").and_then(|v| v.as_u64()) {
        Some(id) => WindowId(id as u32),
        None => return ToolResult { success: false, message: "Missing 'window_id' parameter".to_string() },
    };

    let width = match args.get("width").and_then(|v| v.as_u64()) {
        Some(w) => w as u32,
        None => return ToolResult { success: false, message: "Missing 'width' parameter".to_string() },
    };

    let height = match args.get("height").and_then(|v| v.as_u64()) {
        Some(h) => h as u32,
        None => return ToolResult { success: false, message: "Missing 'height' parameter".to_string() },
    };

    if let Some(handle) = &state.compositor_handle {
        match handle.window_resize(window_id, width, height) {
            Ok(()) => ToolResult { success: true, message: format!("Window {} resized to {}x{}", window_id.0, width, height) },
            Err(e) => ToolResult { success: false, message: format!("Failed to resize window: {}", e) },
        }
    } else {
        ToolResult { success: false, message: "Compositor not initialized".to_string() }
    }
}

/// Tool: Close a window
pub async fn tool_window_close(
    state: &SharedState,
    args: serde_json::Value,
) -> ToolResult {
    let state = state.lock().await;

    let window_id = match args.get("window_id").and_then(|v| v.as_u64()) {
        Some(id) => WindowId(id as u32),
        None => return ToolResult { success: false, message: "Missing 'window_id' parameter".to_string() },
    };

    if let Some(handle) = &state.compositor_handle {
        match handle.window_close(window_id) {
            Ok(()) => ToolResult { success: true, message: format!("Window {} closed", window_id.0) },
            Err(e) => ToolResult { success: false, message: format!("Failed to close window: {}", e) },
        }
    } else {
        ToolResult { success: false, message: "Compositor not initialized".to_string() }
    }
}

/// Tool: List all windows
pub async fn tool_window_list(state: &SharedState) -> ToolResult {
    let state = state.lock().await;

    if let Some(handle) = &state.compositor_handle {
        match handle.window_list() {
            Ok(windows) => {
                let json = serde_json::to_string_pretty(&windows).unwrap_or_else(|_| "[]".to_string());
                ToolResult { success: true, message: json }
            }
            Err(e) => ToolResult { success: false, message: format!("Failed to list windows: {}", e) },
        }
    } else {
        ToolResult { success: false, message: "Compositor not initialized".to_string() }
    }
}

/// Tool: Get screen metadata
pub async fn tool_screen_metadata(state: &SharedState) -> ToolResult {
    let state = state.lock().await;

    if let Some(handle) = &state.compositor_handle {
        match handle.screen_metadata() {
            Ok(screens) => {
                let json = serde_json::to_string_pretty(&screens).unwrap_or_else(|_| "[]".to_string());
                ToolResult { success: true, message: json }
            }
            Err(e) => ToolResult { success: false, message: format!("Failed to get screen info: {}", e) },
        }
    } else {
        ToolResult { success: false, message: "Compositor not initialized".to_string() }
    }
}

/// Tool: Take a screenshot
pub async fn tool_screenshot(
    state: &SharedState,
    args: serde_json::Value,
) -> ToolResult {
    let state = state.lock().await;

    let window_id = args.get("window_id")
        .and_then(|v| v.as_u64())
        .map(|id| WindowId(id as u32));

    if let Some(handle) = &state.compositor_handle {
        match handle.screenshot(window_id) {
            Ok(_data) => {
                // In production, we'd return base64 encoded image
                // For now, return success message
                ToolResult { success: true, message: "Screenshot captured (base64 encoded)".to_string() }
            }
            Err(e) => ToolResult { success: false, message: format!("Failed to screenshot: {}", e) },
        }
    } else {
        ToolResult { success: false, message: "Compositor not initialized".to_string() }
    }
}
