//! Android spike: mobile notes + identity/sign status stubs.
//!
//! The actual mobile entry point already exists in `lib.rs`
//! (`#[cfg_attr(mobile, tauri::mobile_entry_point)] pub fn run()`): the Tauri
//! Android gen-app calls `run()` through that attribute. What this module adds
//! is (a) the design notes for what a mobile build must skip and (b) the only
//! mobile-specific surface in the spike: an identity/signing status stub wired
//! to the NIP-46 backend (`nip46::read_saved_pairing`, `identity::route_sign`)
//! which is the login path built on feat/nip46-remote-signer.
//!
//! Design constraints on Android:
//! - No PTY workspaces: `terminal/` (portable-pty), `host_process`,
//!   `host_mcp`, `host_forward`, the embedded `native_mcp` plugin and mesh
//!   compute stay desktop-only and are gated in `lib.rs`.
//! - Single-instance, updater, window-state/window-controls, CLI linking and
//!   login-shell probing are desktop concepts.
//! - NIP-46 pairing + relay traffic are pure Rust (tokio + tokio-tungstenite +
//!   nostr + rustls) and are expected to be the working core on Android.

use crate::nip46;

type Result<T> = std::result::Result<T, String>;

/// Spike stub: what the mobile shell reports to the frontend before any real
/// identity/par UI exists.
#[tauri::command]
pub(crate) fn mobile_identity_status() -> Result<serde_json::Value> {
    let pairing = nip46::read_saved_pairing();
    Ok(serde_json::json!({
        "platform": "android-spike",
        "capabilities": {
            "nip46_pairing": true,
            "relay": true,
            "pty_workspaces": false,
            "local_agents": false
        },
        "paired": pairing.is_ok_and(|p| p.is_some())
    }))
}
