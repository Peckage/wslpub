# wslpub

Expose services running inside WSL2 on your real Windows host IPv4 by managing port proxy and firewall rules.

## Status

Initial project structure. CLI commands parse and dispatch correctly. Networking logic (WSL IP detection, `netsh` port proxy, firewall rules) is not yet implemented.

## Usage

```
wslpub publish --port 3000
wslpub publish --port 3000 --distro Ubuntu
wslpub publish --port 3000 --distro Ubuntu --host-ip 192.168.1.10
wslpub remove --port 3000
wslpub list
wslpub refresh
```

## Building

```
cargo build
cargo run -- publish --port 3000
cargo run -- --help
```

## Why

When a service (e.g. Next.js) runs inside WSL2 it binds to the WSL-internal IP (`172.x.x.x`). Other devices on your network cannot reach it at that address. `wslpub` creates a Windows port proxy rule so the service is reachable on the real Windows host IP (`192.168.x.x`, `10.x.x.x`, etc.) and refreshes the rule automatically when the WSL2 IP changes on reboot.
