//! Android stub replacing `terminal/` (PTY workspaces are desktop-only).
//!
//! The desktop `terminal/mod.rs` commands stay registered on Android (same
//! command surface, same capabilities), but every session operation refuses:
//! `terminal/unix.rs` links portable-pty and spawns login shells, which the
//! Android core in this spike does not support. Owner lifecycle is kept so the
//! frontend's owner fencing behaves identically until a real mobile story for
//! agents exists.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Same shape as the desktop `Terminals` registry; sessions never exist here.
#[derive(Clone, Default)]
pub(crate) struct Terminals(Arc<Mutex<Registry>>);

#[derive(Default)]
struct Registry {
    stopped: bool,
    owners: HashMap<String, ()>,
}

pub(crate) const REFUSAL: &str = "PTY workspaces are unavailable on Android in this spike";
const MAX_OWNERS: usize = 32;

impl Terminals {
    pub(crate) fn shutdown(&self) -> Result<(), String> {
        if let Ok(mut registry) = self.0.lock() {
            registry.stopped = true;
            registry.owners.clear();
        }
        Ok(())
    }

    fn refused(&self) -> Result<(), String> {
        if self.0.lock().map(|r| r.stopped).unwrap_or(true) {
            Err("Terminals are shut down".into())
        } else {
            Err(REFUSAL.into())
        }
    }
}

#[tauri::command]
pub(crate) async fn terminal_create_owner(
    state: tauri::State<'_, Terminals>,
) -> Result<String, String> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut owners = state
            .0
            .lock()
            .map_err(|_| "Terminal registry is unavailable".to_owned())?;
        if owners.owners.len() >= MAX_OWNERS {
            return Err("Too many terminal owners".into());
        }
        let owner = uuid::Uuid::new_v4().to_string();
        owners.owners.insert(owner.clone(), ());
        Ok(owner)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub(crate) async fn terminal_spawn(
    state: tauri::State<'_, Terminals>,
    owner: String,
) -> Result<String, String> {
    let _ = (&state, &owner);
    Err(super::REFUSAL.into())
}

#[tauri::command]
pub(crate) async fn terminal_read(
    state: tauri::State<'_, Terminals>,
    owner: String,
    id: String,
) -> Result<tauri::ipc::Response, String> {
    let _ = (&state, &owner, &id);
    Err(super::REFUSAL.into())
}

#[tauri::command]
pub(crate) async fn terminal_write(
    state: tauri::State<'_, Terminals>,
    owner: String,
    id: String,
    data: String,
) -> Result<(), String> {
    let _ = (&state, &owner, &id, &data);
    Err(super::REFUSAL.into())
}

#[tauri::command]
pub(crate) async fn terminal_resize(
    state: tauri::State<'_, Terminals>,
    owner: String,
    id: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    let _ = (&state, &owner, &id, &cols, &rows);
    Err(super::REFUSAL.into())
}

#[tauri::command]
pub(crate) async fn terminal_close(
    state: tauri::State<'_, Terminals>,
    owner: String,
    id: String,
) -> Result<(), String> {
    let _ = (&state, &owner, &id);
    Ok(())
}

#[tauri::command]
pub(crate) async fn terminal_close_owner(
    state: tauri::State<'_, Terminals>,
    owner: String,
) -> Result<(), String> {
    let _ = &owner;
    if let Ok(mut owners) = state.0.lock() {
        owners.owners.remove(&owner);
    }
    Ok(())
}
