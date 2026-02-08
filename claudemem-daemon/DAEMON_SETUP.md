# ClaudeMem Daemon Setup Guide

## Overview

ClaudeMem Daemon is a production-ready background service that manages long-term memory storage for Claude AI. This guide covers installation, configuration, and deployment.

## Features

- ✅ Process lifecycle management (start/stop/restart)
- ✅ Graceful shutdown with configurable timeout
- ✅ Signal handling (SIGTERM, SIGINT, SIGHUP)
- ✅ Health checking (periodic and on-demand)
- ✅ PID file management
- ✅ Log rotation (daily, hourly, or size-based)
- ✅ Config file support (YAML/TOML)
- ✅ Systemd service integration

## Installation

### From Source

```bash
# Build the daemon
cargo build --release

# The binary will be at:
# target/release/claudemem-daemon
```

### System-wide Installation

```bash
# Copy binary to system path
sudo cp target/release/claudemem-daemon /usr/bin/

# Create user and group
sudo useradd -r -s /bin/false claudemem

# Create directories
sudo mkdir -p /var/lib/claudemem
sudo mkdir -p /var/log/claudemem
sudo mkdir -p /etc/claudemem

# Set permissions
sudo chown -R claudemem:claudemem /var/lib/claudemem
sudo chown -R claudemem:claudemem /var/log/claudemem
```

## Configuration

### Configuration File Locations

The daemon searches for config files in this order:
1. `./claudemem.yml` (current directory)
2. `./claudemem.yaml`
3. `./claudemem.toml`
4. `~/.config/claudemem/daemon.yml`
5. `~/.config/claudemem/daemon.yaml`
6. `~/.config/claudemem/daemon.toml`
7. `/etc/claudemem/daemon.yml`
8. `/etc/claudemem/daemon.yaml`
9. `/etc/claudemem/daemon.toml`

### TOML Configuration Example

```toml
# /etc/claudemem/daemon.toml

[daemon]
# Graceful shutdown timeout (seconds)
shutdown_timeout_secs = 30

# Health check interval (seconds)
health_check_interval_secs = 10

# PID file path
pid_file = "/var/run/claudemem-daemon.pid"

# Working directory (optional)
work_dir = "/var/lib/claudemem"

[logging]
# Log directory
dir = "/var/log/claudemem"

# Log file prefix
prefix = "claudemem"

# Log level: trace, debug, info, warn, error
level = "info"

# Log rotation strategy
rotation = "daily"  # "daily" | "hourly" | "none"

# Size-based rotation (when rotation = "size")
# rotation.max_size_mb = 100

[api]
# API server configuration (optional)
host = "127.0.0.1"
port = 3777
store_path = "/var/lib/claudemem/store.cmem"
```

### YAML Configuration Example

```yaml
# /etc/claudemem/daemon.yml

daemon:
  shutdown_timeout_secs: 30
  health_check_interval_secs: 10
  pid_file: /var/run/claudemem-daemon.pid
  work_dir: /var/lib/claudemem

logging:
  dir: /var/log/claudemem
  prefix: claudemem
  level: info
  rotation: daily

api:
  host: 127.0.0.1
  port: 3777
  store_path: /var/lib/claudemem/store.cmem
```

### Generate Example Config

```bash
# Print TOML example
claudemem-daemon --example-config > claudemem.toml

# Print YAML example
claudemem-daemon --example-config-yaml > claudemem.yml
```

## Usage

### Starting the Daemon

**Development Mode** (foreground):
```bash
claudemem-daemon start
```

**Production Mode** (background):
```bash
# Using systemd
sudo systemctl start claudemem-daemon

# Using daemon command with custom config
claudemem-daemon start --config /etc/claudemem/daemon.toml
```

### Stopping the Daemon

```bash
# Graceful shutdown
claudemem-daemon stop --pidfile /var/run/claudemem-daemon.pid

# Using systemd
sudo systemctl stop claudemem-daemon
```

### Checking Status

```bash
# Check if daemon is running
claudemem-daemon status --pidfile /var/run/claudemem-daemon.pid

# Using systemd
sudo systemctl status claudemem-daemon
```

### Viewing Logs

```bash
# View journal logs (systemd)
sudo journalctl -u claudemem-daemon -f

# View log files
tail -f /var/log/claudemem/claudemem-*.log
```

## Systemd Service

### Install Service File

```bash
# Copy service file
sudo cp claudemem-daemon.service /etc/systemd/system/

# Reload systemd
sudo systemctl daemon-reload

# Enable service (start on boot)
sudo systemctl enable claudemem-daemon

# Start service
sudo systemctl start claudemem-daemon
```

### Service Management

```bash
# Start
sudo systemctl start claudemem-daemon

# Stop
sudo systemctl stop claudemem-daemon

# Restart
sudo systemctl restart claudemem-daemon

# Status
sudo systemctl status claudemem-daemon

# Reload configuration
sudo systemctl reload claudemem-daemon

# View logs
sudo journalctl -u claudemem-daemon -f
```

## Log Rotation

The daemon supports three rotation strategies:

### Daily Rotation (Default)
```toml
[logging]
rotation = "daily"
```
Creates a new log file each day: `claudemem-2025-01-15.log`

### Hourly Rotation
```toml
[logging]
rotation = "hourly"
```
Creates a new log file each hour: `claudemem-2025-01-15-14.log`

### Size-Based Rotation
```toml
[logging]
rotation = { size = { max_size_mb = 100 } }
```
Creates new log files when size exceeds 100MB

### No Rotation
```toml
[logging]
rotation = "none"
```
Single log file without rotation (not recommended for production)

## Security Considerations

### File Permissions

```bash
# Restrict config file to owner
sudo chmod 600 /etc/claudemem/daemon.toml

# Restrict log directory
sudo chmod 750 /var/log/claudemem

# Restrict data directory
sudo chmod 750 /var/lib/claudemem
```

### Running as Non-Root

The systemd service runs as the `claudemem` user with limited permissions:
- `NoNewPrivileges=true` - Prevent privilege escalation
- `ProtectSystem=strict` - Read-only system directories
- `ProtectHome=true` - No access to home directories
- `PrivateTmp=true` - Isolated /tmp

### PID File Security

The daemon automatically cleans up stale PID files on startup. The PID file is removed on graceful shutdown.

## Troubleshooting

### Daemon Won't Start

```bash
# Check if already running
claudemem-daemon status

# Remove stale PID file
rm /var/run/claudemem-daemon.pid

# Check logs
tail -f /var/log/claudemem/claudemem-*.log
```

### Permission Errors

```bash
# Fix ownership
sudo chown -R claudemem:claudemem /var/lib/claudemem
sudo chown -R claudemem:claudemem /var/log/claudemem

# Fix permissions
sudo chmod 750 /var/lib/claudemem
sudo chmod 750 /var/log/claudemem
```

### Health Check Failing

```bash
# Check daemon status
claudemem-daemon status

# View recent logs
tail -100 /var/log/claudemem/claudemem-$(date +%Y-%m-%d).log

# Check resource usage
top -p $(cat /var/run/claudemem-daemon.pid)
```

### High Memory Usage

The daemon may use more memory when:
- Large store files are loaded
- Many concurrent health checks run
- Log buffers fill before rotation

Solutions:
- Reduce `health_check_interval_secs`
- Enable log rotation with smaller max_size_mb
- Monitor with `systemctl status claudemem-daemon`

## Performance Tuning

### Health Check Interval

Default: 10 seconds

For lower CPU usage:
```toml
[daemon]
health_check_interval_secs = 30
```

For faster detection:
```toml
[daemon]
health_check_interval_secs = 5
```

### Shutdown Timeout

Default: 30 seconds

For slower systems:
```toml
[daemon]
shutdown_timeout_secs = 60
```

For quick shutdowns:
```toml
[daemon]
shutdown_timeout_secs = 10
```

## Monitoring

### System Metrics

```bash
# CPU and memory usage
top -p $(cat /var/run/claudemem-daemon.pid)

# Disk usage
du -sh /var/lib/claudemem
du -sh /var/log/claudemem

# Open files
lsof -p $(cat /var/run/claudemem-daemon.pid) | wc -l
```

### Health Checks

The daemon exposes health status through the PID file:
```bash
claudemem-daemon status
```

Returns:
- ✅ Running - Process is active
- ❌ Not running - PID file exists but process dead
- ⚠️ Stale PID - PID file exists but needs cleanup

## Upgrading

### In-Place Upgrade

```bash
# Stop daemon
sudo systemctl stop claudemem-daemon

# Backup data
sudo cp -r /var/lib/claudemem /var/lib/claudemem.backup

# Replace binary
sudo cp target/release/claudemem-daemon /usr/bin/

# Start daemon
sudo systemctl start claudemem-daemon

# Verify
sudo systemctl status claudemem-daemon
```

### Rolling Restart (Multiple Instances)

```bash
# Stop instance 1
sudo systemctl stop claudemem-daemon@1

# Upgrade binary
sudo cp target/release/claudemem-daemon /usr/bin/

# Start instance 1
sudo systemctl start claudemem-daemon@1

# Repeat for other instances
```

## Support

- GitHub Issues: https://github.com/yourusername/claudemem-rust/issues
- Documentation: https://github.com/yourusername/claudemem-rust/docs
- Logs: `/var/log/claudemem/`
- Config: `/etc/claudemem/daemon.toml`
