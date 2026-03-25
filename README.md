# AI Desktop Compositor

An AI-driven Wayland compositor using wlroots, exposing window management via MCP.

## Architecture

```
Python MCP Server (Phase 0)
    │
    │ MCP over HTTP (localhost)
    ▼
AI Desktop Compositor (Phase 1)
    │
    ├── wlroots Wayland Compositor
    └── MCP Server (window management tools)
```

## Components

### `ai-desktop-compositor` (main binary)
- wlroots-based Wayland compositor
- Window management (move, resize, minimize, maximize, close)
- Screen capture and metadata

### `compositor-mcp-server` (MCP binary)
- MCP server exposing window management tools
- Binds to `127.0.0.1:8765` only
- Auth via `COMPOSITOR_MCP_KEY` environment variable

## MCP Tools

| Tool | Description |
|------|-------------|
| `window_move` | Move window to (x, y) |
| `window_resize` | Resize window to (width, height) |
| `window_close` | Close a window |
| `window_list` | List all windows with metadata |
| `screen_metadata` | Get screen information |
| `screenshot` | Capture screenshot |

## Security

- Compositor MCP server **only binds to localhost**
- Authentication via shared `COMPOSITOR_MCP_KEY`
- Python MCP Server is the only authorized client
- Safe/Elevated/BLOCKED permission model from Phase 0 applies

## Development

```bash
# Build
cargo build

# Run MCP server (requires COMPOSITOR_MCP_KEY)
COMPOSITOR_MCP_KEY=secret cargo run --bin compositor-mcp-server

# Run full compositor (stubbed)
COMPOSITOR_MCP_KEY=secret cargo run
```

## Requirements

- Rust 1.75+
- wlroots development libraries (`libwlroots-dev`)
- Wayland development libraries

## License

MIT
