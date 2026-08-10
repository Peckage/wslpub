use anyhow::Result;

/// List all currently published port mappings.
///
/// Real implementation will read persisted mappings from config
/// and display them in a human-readable table.
pub fn run() -> Result<()> {
    println!("list called");
    println!("  → no mappings stored yet (not yet implemented)");
    Ok(())
}
