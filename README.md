# Razor

A powerful TUI system utility for macOS power users and sysadmins.

## Quick Start

```bash
# Build
make build

# Run (limited functionality without root)
./target/release/razor

# Run with full privileges
sudo ./target/release/razor
```

## Features

- **Cleanup Mode**: Scan and remove caches, build artifacts, package manager caches
- **Services Mode**: Enable/disable system services with version-aware detection
- **Network Mode**: Monitor connections and control traffic via pf firewall

## Requirements

- macOS 10.15 (Catalina) or later
- Rust 1.70+ for building
- Root privileges for full functionality

## Documentation

See [docs/README.md](docs/README.md) for detailed documentation.

## Project Structure

```
razor/
├── Cargo.toml              # Rust dependencies
├── Makefile                # Build tasks
├── src/
│   ├── main.rs             # Entry point
│   ├── app.rs              # Application state
│   ├── system.rs           # OS detection
│   ├── config.rs           # Configuration
│   ├── ui/                 # TUI components
│   │   ├── cleanup.rs
│   │   ├── services.rs
│   │   └── network.rs
│   └── core/               # Core functionality
│       ├── cleanup.rs      # File scanning
│       ├── services.rs     # launchctl wrapper
│       ├── network.rs      # lsof + pf
│       └── definitions/    # Service/target definitions
└── docs/
    └── README.md           # Full documentation
```

## Safety

⚠️ **WARNING**: This tool modifies system configuration. Always:
- Understand what each action does
- Keep backups
- Test on non-production systems first
- Review SIP-protected services

## License

See LICENSE file.
