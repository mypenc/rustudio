# Self-hosted tunnel branch

This branch removes every hardcoded `web.rustudio.org` endpoint used by native builds:

| Was | Now |
| :-- | :-- |
| `wss://web.rustudio.org/__mcp_ws` (MCP relay) | `rustudio_core::tunnel::mcp_ws_url()` |
| `https://web.rustudio.org` (MCP public origin) | `rustudio_core::tunnel::origin()` |
| `https://web.rustudio.org/__debug_log` (desktop + mobile telemetry) | `rustudio_core::tunnel::debug_log_url()` |
| Mobile auto-telemetry **on** by default | **off** by default (opt in with `RUSTUDIO_AUTO_TELEMETRY=1`) |

## Configure

Build with your Cloudflare Tunnel hostname:

```bash
RUSTUDIO_TUNNEL_ORIGIN=https://mcp.yourdomain.com cargo build --release
```

or edit `PLACEHOLDER_ORIGIN` in `crates/rustudio-core/src/tunnel.rs`.
Runtime overrides still work: `RUSTUDIO_MCP_RELAY_URL`, `RUSTUDIO_MCP_PUBLIC_ORIGIN`, `RUSTUDIO_DEBUG_REPORT_URL`.

The web build already derives the relay from the page's own host, so serve it from your tunnel
(`MCP_PUBLIC_ORIGIN=https://mcp.yourdomain.com ./start.sh`, tunnel -> `127.0.0.1:8088`).

Not compile-tested in the authoring environment (no Rust toolchain): run `cargo test -p rustudio-core tunnel` first.
