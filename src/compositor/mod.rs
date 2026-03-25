//! Wayland Compositor using wlroots
//!
//! This module implements a basic Wayland compositor using the wlroots library.
//! It provides window management capabilities that are exposed via MCP.

pub mod window;
pub mod surface;

use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Window handle wrapper
pub use crate::mcp::WindowId;

/// Window information stored by compositor
#[derive(Debug, Clone)]
pub struct Window {
    pub id: WindowId,
    pub title: String,
    pub app_id: Option<String>,
    pub geometry: crate::mcp::Rectangle,
    pub is_focused: bool,
    pub is_maximized: bool,
    pub is_minimized: bool,
}

/// Compositor state
pub struct Compositor {
    /// All managed windows
    windows: HashMap<WindowId, Window>,
    /// Currently focused window
    focused_window: Option<WindowId>,
    /// Next available window ID
    next_window_id: u32,
}

impl Compositor {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
            focused_window: None,
            next_window_id: 1,
        }
    }

    /// Generate a new unique window ID
    pub fn new_window_id(&mut self) -> WindowId {
        let id = WindowId(self.next_window_id);
        self.next_window_id += 1;
        id
    }

    /// Add a new window to the compositor
    pub fn add_window(&mut self, title: String, app_id: Option<String>, geometry: crate::mcp::Rectangle) -> WindowId {
        let id = self.new_window_id();
        let window = Window {
            id,
            title,
            app_id,
            geometry,
            is_focused: false,
            is_maximized: false,
            is_minimized: false,
        };
        self.windows.insert(id, window);
        id
    }

    /// Get window by ID
    pub fn get_window(&self, id: WindowId) -> Option<&Window> {
        self.windows.get(&id)
    }

    /// Get mutable window by ID
    pub fn get_window_mut(&mut self, id: WindowId) -> Option<&mut Window> {
        self.windows.get_mut(&id)
    }

    /// List all windows
    pub fn list_windows(&self) -> Vec<crate::mcp::WindowMetadata> {
        self.windows.values()
            .map(|w| crate::mcp::WindowMetadata {
                id: w.id,
                title: w.title.clone(),
                app_id: w.app_id.clone(),
                geometry: w.geometry,
                is_focused: w.is_focused,
            })
            .collect()
    }

    /// Set focused window
    pub fn set_focused(&mut self, id: WindowId) {
        // Clear old focus
        if let Some(old) = self.focused_window {
            if let Some(window) = self.windows.get_mut(&old) {
                window.is_focused = false;
            }
        }

        // Set new focus
        if let Some(window) = self.windows.get_mut(&id) {
            window.is_focused = true;
            self.focused_window = Some(id);
        }
    }

    /// Move a window to a new position
    pub fn move_window(&mut self, id: WindowId, x: i32, y: i32) -> Result<()> {
        let window = self.windows.get_mut(&id)
            .ok_or_else(|| anyhow::anyhow!("Window not found: {:?}", id))?;

        window.geometry.x = x;
        window.geometry.y = y;
        Ok(())
    }

    /// Resize a window
    pub fn resize_window(&mut self, id: WindowId, width: u32, height: u32) -> Result<()> {
        let window = self.windows.get_mut(&id)
            .ok_or_else(|| anyhow::anyhow!("Window not found: {:?}", id))?;

        window.geometry.width = width;
        window.geometry.height = height;
        Ok(())
    }

    /// Close a window
    pub fn close_window(&mut self, id: WindowId) -> Result<()> {
        self.windows.remove(&id)
            .ok_or_else(|| anyhow::anyhow!("Window not found: {:?}", id))?;
        Ok(())
    }

    /// Minimize a window
    pub fn minimize_window(&mut self, id: WindowId) -> Result<()> {
        let window = self.windows.get_mut(&id)
            .ok_or_else(|| anyhow::anyhow!("Window not found: {:?}", id))?;

        window.is_minimized = true;
        Ok(())
    }

    /// Maximize a window
    pub fn maximize_window(&mut self, id: WindowId) -> Result<()> {
        let window = self.windows.get_mut(&id)
            .ok_or_else(|| anyhow::anyhow!("Window not found: {:?}", id))?;

        window.is_maximized = true;
        window.geometry = crate::mcp::Rectangle {
            x: 0,
            y: 0,
            width: 1920,  // Would come from output dimensions
            height: 1080,
        };
        Ok(())
    }
}

impl Default for Compositor {
    fn default() -> Self {
        Self::new()
    }
}

/// Shared compositor state
pub type SharedCompositor = Arc<Mutex<Compositor>>;
