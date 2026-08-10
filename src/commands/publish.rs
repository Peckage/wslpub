use anyhow::Result;

/// Publish a WSL2 port to the Windows host.
///
/// Real implementation will:
///   1. Detect the WSL2 IP via `wsl hostname -I`
///   2. Create a `netsh interface portproxy` rule
///   3. Add a Windows firewall inbound rule for the port
///   4. Persist the mapping to config for later refresh
pub fn run(port: u16, distro: Option<String>, host_ip: Option<String>) -> Result<()> {
    println!("publish called");
    println!("  port:    {}", port);
    println!("  distro:  {}", distro.as_deref().unwrap_or("(default)"));
    println!("  host_ip: {}", host_ip.as_deref().unwrap_or("(auto-detect)"));
    println!("  → networking logic not yet implemented");
    Ok(())
}
