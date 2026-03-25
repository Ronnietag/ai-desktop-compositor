//! AI Desktop Compositor Library
//!
//! Core components for the AI-driven Wayland compositor.

pub mod compositor;
pub mod mcp;

pub use compositor::{Compositor, SharedCompositor};
pub use mcp::{CompositorHandle, CompositorState, SharedState, WindowId, WindowMetadata, Rectangle, ScreenInfo};
