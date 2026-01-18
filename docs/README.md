# Razor

A powerful macOS system utility for power users and sysadmins. Razor provides three core capabilities: cleanup of unwanted cache files and old packages, management of system services, and network traffic filtering via pf firewall integration.

## Features

### 1. Cleanup Mode
- Scan and remove user and system caches
- Clean Xcode build artifacts and iOS simulators
- Remove Homebrew, npm, pnpm, yarn caches
- Clear trash and application support caches
- Size calculation for all targets
- Selective deletion with checkbox interface

### 2. Services Mode
- List all LaunchDaemons and LaunchAgents
- Version-aware service detection (macOS 10.15 - 15.x)
- Enable/disable resource-intensive services:
  - Spotlight indexing
  - Apple Intelligence (15.0+)
  - Siri and voice assistant
  - Time Machine backups
  - AirDrop and Handoff
  - Game Mode (14.0+)
  - Stage Manager (13.0+)
  - Focus modes (12.0+)
- SIP-protected service indicators
- Modern and legacy launchctl support

### 3. Network Mode
- Real-time network connection monitoring via lsof
- Process-level connection visibility
- pf firewall integration for blocking/allowing traffic
- Persistent rules via pf anchors
- Per-app network control

## System Requirements

- macOS 10.15 (Catalina) or later
- Rust 1.70+ (for building from source)
- Root privileges for:
  - System cache cleanup
  - Service management
  - Network filtering (pf)

## Installation

### From Source

```bash
git clone <repository-url>
cd razor
make build
sudo make install
```

### Running

```bash
# Without root (limited functionality)
razor

# With root privileges (full functionality)
sudo razor
```

## Usage

### Navigation

- `j/k` or `↑/↓` - Move up/down in lists
- `1/2/3` - Switch between Cleanup/Services/Network tabs
- `Tab` - Next tab
- `Space` - Select/toggle item
- `Enter` - Execute action (delete, enable/disable, block/allow)
- `?` - Toggle help
- `q` or `Esc` - Quit

### Cleanup Mode

1. Navigate to items with `j/k`
2. Select items to delete with `Space`
3. Press `Enter` to delete selected items
4. Confirm deletion when prompted

### Services Mode

1. Browse available services
2. Services show status indicators:
   - `●` Running (green)
   - `○` Stopped (red)
   - `[15.0+]` Minimum version badge
   - `🔒` SIP-protected (read-only)
3. Press `Space` or `Enter` to toggle service state
4. Changes take effect immediately

### Network Mode

1. View active network connections by process
2. Press `Space` or `Enter` to block/allow traffic
3. Rules are persisted to `/etc/pf.anchors/razor`
4. Blocked connections show `✗` (red)
5. Allowed connections show `✓` (green)

## Configuration

Configuration file: `~/.config/razor/config.toml`

```toml
[cleanup]
skip_paths = [
    "~/Library/Caches/com.important.app"
]

[services]
protected = [
    "com.apple.mds"  # Never disable Spotlight
]

[network]
auto_block = []  # Apps to auto-block on startup
anchor_path = "/etc/pf.anchors/razor"
```

## Safety Warnings

### ⚠️ System Services

- Disabling system services can cause instability
- SIP-protected services cannot be modified (by design)
- Some services are critical for macOS functionality
- Always understand what a service does before disabling it
- Keep a backup or recovery plan

### ⚠️ Cleanup Operations

- Deleted files cannot be recovered (no trash)
- System caches may be recreated automatically
- Some applications may behave unexpectedly after cache deletion
- Xcode may need to rebuild derived data
- Always verify selections before deleting

### ⚠️ Network Filtering

- Blocking system services can break functionality
- pf rules require root privileges to modify
- Incorrect rules can block all network traffic
- Rules persist across reboots
- Test rules carefully before making permanent

### ⚠️ Root Privileges

- Running with sudo grants full system access
- Review code before running as root
- Only use on systems you control
- Understand the implications of each action

## OS Version Compatibility

Razor automatically detects your macOS version and adapts:

| macOS Version | Codename | launchctl | Features |
|---------------|----------|-----------|----------|
| 15.x | Sequoia | Modern | Apple Intelligence services |
| 14.x | Sonoma | Modern | Game Mode services |
| 13.x | Ventura | Modern | Stage Manager |
| 12.x | Monterey | Modern | Focus modes |
| 11.x | Big Sur | Modern | ARM64 support |
| 10.15 | Catalina | Legacy | Intel only |

## Architecture

```
┌─────────────────────────────────────────┐
│           TUI Layer (ratatui)           │
│  ┌─────────┬──────────┬──────────────┐  │
│  │ Cleanup │ Services │   Network    │  │
│  └─────────┴──────────┴──────────────┘  │
├─────────────────────────────────────────┤
│            Core Modules                 │
│  ┌─────────┬──────────┬──────────────┐  │
│  │ Scanner │ launchctl│ lsof + pf    │  │
│  └─────────┴──────────┴──────────────┘  │
├─────────────────────────────────────────┤
│       System Detection Layer            │
│  • OS version • SIP status • Root check │
└─────────────────────────────────────────┘
```

## Building

```bash
# Check code
make check

# Format code
make fmt

# Run linter
make lint

# Build release binary
make build

# Run tests
make test
```

## Troubleshooting

### "Operation not permitted" errors
- Run with `sudo` for system-level operations
- Check SIP status: `csrutil status`
- Some operations require SIP to be disabled (not recommended)

### Services won't disable
- Verify you're running as root
- Check if service is SIP-protected (🔒 indicator)
- System services may restart automatically

### Network rules not working
- Ensure pf is enabled: `sudo pfctl -e`
- Check anchor is loaded: `sudo pfctl -a razor -s rules`
- Verify anchor file exists: `/etc/pf.anchors/razor`

### TUI display issues
- Ensure terminal supports UTF-8
- Try a different terminal emulator
- Check terminal size (minimum 80x24)

## License

See LICENSE file for details.

## Contributing

Contributions welcome. Please follow conventional commit format.

## Disclaimer

This tool modifies system configuration and can affect system stability. Use at your own risk. Always maintain backups and understand the implications of each action. The authors are not responsible for any damage or data loss.
