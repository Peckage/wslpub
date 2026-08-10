use clap::{Parser, Subcommand};

/// wslpub — expose WSL2 services on your real Windows host IP
#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Publish a WSL2 port to the Windows host IP, creating port proxy and firewall rules
    Publish {
        /// The local port that the WSL2 service is listening on
        #[arg(long)]
        port: u16,

        /// WSL2 distro name to target (defaults to the default distro if omitted)
        #[arg(long)]
        distro: Option<String>,

        /// Windows host IP to bind on (auto-detected if omitted)
        #[arg(long)]
        host_ip: Option<String>,
    },

    /// Remove a previously published port, cleaning up port proxy and firewall rules
    Remove {
        /// The port to remove
        #[arg(long)]
        port: u16,
    },

    /// List all currently published port mappings
    List,

    /// Re-detect the WSL2 IP and refresh all active port proxy rules
    Refresh,
}
