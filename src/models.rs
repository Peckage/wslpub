use serde::{Deserialize, Serialize};

/// Represents a single active port mapping from a WSL2 service to the Windows host.
///
/// This struct will be used once the real networking logic is implemented —
/// it holds everything needed to create, identify, and clean up a port proxy rule.
// Not yet used — will be referenced once publish/list/remove are fully implemented.
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortMapping {
    /// The port the WSL2 service listens on (and the port exposed on the host)
    pub port: u16,

    /// The WSL2 internal IP at the time the mapping was created (e.g. 172.x.x.x)
    pub wsl_ip: String,

    /// The Windows host IP the port is bound on (e.g. 192.168.x.x)
    pub host_ip: String,

    /// The WSL2 distro this mapping targets, if specified explicitly
    pub distro: Option<String>,
}
