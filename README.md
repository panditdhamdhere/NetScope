# NetScope

**NetScope** is a real-time network connection visualizer built with Rust and Tauri. It discovers every TCP/UDP connection on your machine, maps them to processes, resolves remote hosts, and renders an interactive force-directed graph.

```
Chrome ──────► google.com
VSCode ──────► github.com
Spotify ─────► cdn.spotify.com
Discord ─────► discord.gg
```

## Features

- **Real-time discovery** — TCP/UDP enumeration every 2 seconds via `netstat2`
- **Process identification** — PID → process name mapping via `sysinfo`
- **DNS resolution** — Reverse DNS with TTL caching
- **Interactive graph** — React Flow with force-directed layout, zoom, pan, search
- **Connection details** — Click any edge for full connection metadata
- **Top talkers** — Sidebar ranking processes by connection count
- **Threat detection** — TOR nodes, connection spikes, excessive outbound traffic
- **Geolocation** — Optional country/region/city with flag display
- **Export** — JSON and PNG export, snapshot history, timeline replay
- **WebSocket API** — Live graph stream at `ws://127.0.0.1:9876/ws`

## Architecture

```
src-tauri/src/
├── network/
│   ├── connections.rs      # netstat2 TCP/UDP enumeration
│   ├── packet_monitor.rs   # pnet interface traffic estimation
│   └── dns_resolver.rs     # Cached reverse DNS
├── process/
│   └── process_mapper.rs   # sysinfo PID → name mapping
├── graph/
│   └── graph_builder.rs    # Node/edge aggregation
├── api/
│   └── websocket.rs        # Axum WebSocket broadcaster
├── threat/
│   └── detector.rs         # Suspicious connection rules
├── geo/
│   └── locator.rs          # IP geolocation (extensible)
├── history/
│   └── store.rs            # Snapshot ring buffer
└── monitor.rs              # 2-second scan orchestrator
```

## Tech Stack

| Layer    | Technology                          |
|----------|-------------------------------------|
| Backend  | Rust, tokio, sysinfo, netstat2, pnet |
| Desktop  | Tauri v2                            |
| Frontend | React, TypeScript, React Flow       |
| API      | WebSocket (Axum) + Tauri commands   |

## Prerequisites

- **Rust** stable (1.77+)
- **Node.js** 18+
- **macOS** / Linux / Windows

On macOS, NetScope uses the system network APIs. Some features (full packet capture) may require elevated privileges.

## Build & Run

```bash
# Install frontend dependencies
npm install

# Development mode (Tauri + Vite hot reload)
npm run tauri dev

# Production build (creates .dmg / .msi / .deb)
npm run tauri build
```

> **Important:** Use `npm run tauri dev` — not `npm run dev`. The latter opens only the frontend in a browser without the Rust backend.

## Download & Deploy

NetScope is a desktop app distributed via **GitHub Releases**.

1. Push to GitHub (see [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md))
2. Tag a release: `git tag v0.1.0 && git push origin v0.1.0`
3. GitHub Actions builds installers for macOS, Linux, and Windows
4. Users download from **Releases → Latest**

Full guide: **[docs/DEPLOYMENT.md](docs/DEPLOYMENT.md)**

## WebSocket API

Connect to `ws://127.0.0.1:9876/ws` to receive live graph updates:

```json
{
  "nodes": [
    {
      "id": "process:Google Chrome",
      "label": "Google Chrome",
      "node_type": "PROCESS",
      "icon": "browser",
      "connection_count": 54
    },
    {
      "id": "host:google.com",
      "label": "google.com",
      "node_type": "REMOTE_HOST",
      "icon": "unknown",
      "connection_count": 54,
      "geo": {
        "country": "United States",
        "country_code": "US",
        "region": "California",
        "city": "Mountain View"
      }
    }
  ],
  "edges": [
    {
      "id": "process:Google Chrome->host:google.com",
      "source": "process:Google Chrome",
      "target": "host:google.com",
      "connection_count": 54,
      "suspicious": false,
      "animated": true
    }
  ],
  "stats": {
    "total_connections": 54,
    "total_processes": 12,
    "total_remote_hosts": 28,
    "top_talkers": [{ "process_name": "Google Chrome", "connection_count": 54 }],
    "threats": [],
    "timestamp": "2026-06-23T12:00:00Z"
  }
}
```

## Tauri Commands

| Command            | Description                    |
|--------------------|--------------------------------|
| `get_latest_graph` | Latest graph payload           |
| `get_snapshots`    | All timeline snapshots         |
| `get_snapshot_at`  | Snapshot at index              |
| `export_graph_json`| Export history as JSON         |
| `get_ws_port`      | WebSocket port (9876)          |

## Testing

```bash
# Rust unit + integration tests
cd src-tauri && cargo test

# Frontend tests
npm test
```

## Performance

Designed for:
- **< 100 MB RAM** — Ring-buffer history, DNS cache, aggregated graph nodes
- **< 5% CPU** — 2-second polling interval, incremental DNS resolution
- **10,000+ connections** — HashMap aggregation, no per-connection UI nodes

## UI Layout

```
┌─────────────────────────────────────────────┐
│  NetScope          stats    [Export buttons]│
├─────────────────────────────────────────────┤
│  🔍 Search                         ● Live   │
├─────────────────────────────────────────────┤
│                                             │
│              Graph Area (React Flow)         │
│                                             │
├──────────────────────┬──────────────────────┤
│  Top Talkers         │  Connection Details  │
├──────────────────────┴──────────────────────┤
│  ▶ Replay  ⏹ Stop  ────●──── 360 snapshots  │
└─────────────────────────────────────────────┘
```

## Screenshots

See [docs/mockup.svg](docs/mockup.svg) for a UI mockup.

## License

MIT
