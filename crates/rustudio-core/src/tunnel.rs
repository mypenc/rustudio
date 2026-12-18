//! Single source of truth for the self-hosted MCP / diagnostics origin.
//!
//! Set `RUSTUDIO_TUNNEL_ORIGIN` at build time (e.g. `https://mcp.example.com`),
//! or edit `PLACEHOLDER_ORIGIN` below. Nothing in this fork talks to
//! `web.rustudio.org` any more.

/// Replace with your Cloudflare Tunnel hostname if you don't set the env var.
pub const PLACEHOLDER_ORIGIN: &str = "https://mcp.example.com";

const ORIGIN: &str = match option_env!("RUSTUDIO_TUNNEL_ORIGIN") {
    Some(v) => v,
    None => PLACEHOLDER_ORIGIN,
};

/// `https://<tunnel>` without a trailing slash.
pub fn origin() -> String {
    ORIGIN.trim().trim_end_matches('/').to_string()
}

/// `wss://<tunnel>/__mcp_ws` (or `ws://` for an `http://` origin).
pub fn mcp_ws_url() -> String {
    let o = origin();
    let ws = if let Some(rest) = o.strip_prefix("https://") {
        format!("wss://{rest}")
    } else if let Some(rest) = o.strip_prefix("http://") {
        format!("ws://{rest}")
    } else {
        format!("wss://{o}")
    };
    format!("{ws}/__mcp_ws")
}

/// `https://<tunnel>/__debug_log`
pub fn debug_log_url() -> String {
    format!("{}/__debug_log", origin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls_derive_from_origin() {
        assert!(mcp_ws_url().ends_with("/__mcp_ws"));
        assert!(mcp_ws_url().starts_with("wss://") || mcp_ws_url().starts_with("ws://"));
        assert!(debug_log_url().ends_with("/__debug_log"));
        assert!(!origin().ends_with('/'));
    }
}
