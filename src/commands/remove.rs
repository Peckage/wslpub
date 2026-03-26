use anyhow::Result;

/// Remove a published port mapping from the Windows host.
///
/// Real implementation will:
///   1. Delete the matching `netsh interface portproxy` rule
///   2. Remove the corresponding Windows firewall rule
///   3. Remove the mapping from config
pub fn run(port: u16) -> Result<()> {
    println!("remove called");
    println!("  port: {}", port);
    println!("  → networking logic not yet implemented");
    Ok(())
}
