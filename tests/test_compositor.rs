//! Tests for compositor core functionality.

use ai_desktop_compositor::compositor::Compositor;
use ai_desktop_compositor::mcp::{Rectangle, WindowId};

#[test]
fn test_compositor_new() {
    let compositor = Compositor::new();
    assert!(compositor.windows.is_empty());
}

#[test]
fn test_add_window() {
    let mut compositor = Compositor::new();

    let geometry = Rectangle {
        x: 100,
        y: 100,
        width: 800,
        height: 600,
    };

    let id = compositor.add_window(
        "Test Window".to_string(),
        Some("test-app".to_string()),
        geometry,
    );

    assert_eq!(id.0, 1);
    assert_eq!(compositor.windows.len(), 1);
}

#[test]
fn test_window_operations() {
    let mut compositor = Compositor::new();

    let geometry = Rectangle {
        x: 0,
        y: 0,
        width: 800,
        height: 600,
    };

    let id = compositor.add_window("Test".to_string(), None, geometry);

    // Test move
    compositor.move_window(id, 200, 300).unwrap();
    let window = compositor.get_window(id).unwrap();
    assert_eq!(window.geometry.x, 200);
    assert_eq!(window.geometry.y, 300);

    // Test resize
    compositor.resize_window(id, 1024, 768).unwrap();
    let window = compositor.get_window(id).unwrap();
    assert_eq!(window.geometry.width, 1024);
    assert_eq!(window.geometry.height, 768);
}

#[test]
fn test_close_window() {
    let mut compositor = Compositor::new();

    let geometry = Rectangle {
        x: 0,
        y: 0,
        width: 800,
        height: 600,
    };

    let id = compositor.add_window("Test".to_string(), None, geometry);
    assert_eq!(compositor.windows.len(), 1);

    compositor.close_window(id).unwrap();
    assert_eq!(compositor.windows.len(), 0);
}

#[test]
fn test_list_windows() {
    let mut compositor = Compositor::new();

    let geometry = Rectangle {
        x: 0,
        y: 0,
        width: 800,
        height: 600,
    };

    compositor.add_window("Window 1".to_string(), Some("app1".to_string()), geometry);
    compositor.add_window("Window 2".to_string(), Some("app2".to_string()), geometry);

    let windows = compositor.list_windows();
    assert_eq!(windows.len(), 2);
}

#[test]
fn test_window_not_found() {
    let mut compositor = Compositor::new();

    let result = compositor.move_window(WindowId(999), 0, 0);
    assert!(result.is_err());

    let result = compositor.close_window(WindowId(999));
    assert!(result.is_err());
}
