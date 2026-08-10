// Config persistence stubs — none of this is called yet.
// The real implementation will handle config file I/O once the command handlers are built out.
#![allow(dead_code)]

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::models::PortMapping;

/// Persisted application state — the list of active port mappings.
///
/// Will eventually be read from and written to a JSON file
/// (e.g. `%APPDATA%\wslpub\config.json` on Windows).
// Not yet used — will be wired up once config persistence is implemented.
#[allow(dead_code)]
#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub mappings: Vec<PortMapping>,
}

/// Load config from disk.
///
/// Real implementation will locate and parse the config file.
/// Returns an empty config for now.
pub fn load() -> Result<Config> {
    // TODO: read from config file path
    Ok(Config {
        mappings: Vec::new(),
    })
}

/// Save config to disk.
///
/// Real implementation will serialize `config` to JSON and write it to the config file.
pub fn save(_config: &Config) -> Result<()> {
    // TODO: write to config file path
    Ok(())
}
