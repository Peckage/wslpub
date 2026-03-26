use anyhow::Result;

/// Re-detect the WSL2 IP and refresh all active port proxy rules.
///
/// Real implementation will:
///   1. Run `wsl hostname -I` to get the current WSL2 IP
///   2. Compare against stored mappings
///   3. Update any `netsh` rules where the WSL IP has changed
pub fn run() -> Result<()> {
    println!("refresh called");
    println!("  → WSL IP detection and rule refresh not yet implemented");
    Ok(())
}
