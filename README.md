<p align="center">
  <h1 align="center">NetScope</h1>
  <p align="center">
    <strong>A fast, cross-platform terminal UI for real-time network port monitoring</strong>
  </p>
  <p align="center">
    <a href="#features">Features</a> &bull;
    <a href="#installation">Installation</a> &bull;
    <a href="#usage">Usage</a> &bull;
    <a href="#keybindings">Keybindings</a> &bull;
    <a href="#how-it-works">How It Works</a>
  </p>
</p>

---

NetScope is a lightweight TUI (Terminal User Interface) application that gives you real-time visibility into your machine's network activity. See every open port, active connection, listening service, and the process behind it — all from your terminal.

```
┌─ NetScope - Network Port Monitor ─────────────────────────────────────┐
│  Connections  |  Listeners  |  Port Scanner                           │
├───────────────────────────────────────────────────────────────────────┤
│ Proto  Local Address       Remote Address       State        Process  │
│ TCP    0.0.0.0:8080        0.0.0.0:0            LISTEN       nginx    │
│ TCP    127.0.0.1:5432      0.0.0.0:0            LISTEN       postgres │
│ TCP    192.168.1.10:54162  34.107.243.93:443    ESTABLISHED  firefox  │
│ TCP    192.168.1.10:22     10.0.0.5:49823       ESTABLISHED  sshd     │
│ UDP    0.0.0.0:53          -                    STATELESS    dnsmasq  │
├───────────────────────────────────────────────────────────────────────┤
│ q:Quit | Tab:Switch | j/k:Navigate | /:Filter | s:Scan | ?:Help      │
└───────────────────────────────────────────────────────────────────────┘
```

## Features

- **Live Connections Dashboard** — View all TCP/UDP connections with state, PID, process name, and service identification, auto-refreshing every 1.5 seconds
- **Listening Ports Panel** — Dedicated view of all ports in LISTEN state so you can see exactly what's exposed on your machine
- **Port Scanner** — Scan common ports on localhost to find open, closed, and filtered ports with service identification
- **Service Identification** — Automatically maps ports to well-known services (HTTP, SSH, PostgreSQL, Redis, etc.)
- **Process Attribution** — See which process owns each connection
- **Filtering** — Type `/` to filter connections by process name, port, protocol, service, or state
- **Cross-Platform** — Native support for Linux, macOS, and Windows
- **Zero Config** — Just run it. No setup, no config files, no dependencies

## Installation

### From source (recommended)

```bash
# Clone the repository
git clone https://github.com/ghostface-bz/netscope.git
cd netscope

# Build optimized release
cargo build --release

# The binary is at ./target/release/netscope
```

### Run directly

```bash
cargo run --release
```

## Usage

```bash
# See your own connections
netscope

# See ALL processes (recommended — requires root/admin)
sudo netscope
```

> **Why sudo?** Without elevated privileges, you can only see connections owned by your user. With `sudo`, NetScope can read all processes' socket information, giving you the complete picture.

### Platform Notes

| Platform | How it works | Elevated access |
|----------|-------------|-----------------|
| **Linux** | Reads `/proc/net/tcp`, `/proc/net/udp` directly | `sudo` for all processes |
| **macOS** | Parses `netstat -anv` output | `sudo` for full PID visibility |
| **Windows** | Parses `netstat -ano` output | Run as Administrator |

## Keybindings

| Key | Action |
|-----|--------|
| `Tab` / `Shift+Tab` | Switch between tabs |
| `j` / `Down` | Move selection down |
| `k` / `Up` | Move selection up |
| `/` | Start filter mode (type to search) |
| `Enter` | Apply filter |
| `Esc` | Clear filter / close help |
| `s` | Scan common ports (Scanner tab) |
| `r` | Force refresh connections |
| `?` | Toggle help overlay |
| `q` | Quit |
| `Ctrl+C` | Force quit |

## Tabs

### Connections
Shows **all** active network connections (TCP + UDP, IPv4 + IPv6):
- Protocol, local/remote addresses, connection state
- PID and process name
- Service identification from well-known port mapping
- Color-coded states: green=ESTABLISHED, cyan=LISTEN, yellow=TIME_WAIT, red=CLOSED

### Listeners
Focused view of **only** ports in LISTEN state — these are services actively accepting connections on your machine.

### Port Scanner
Scans ~50 common ports on `localhost` using TCP connect:
- **Open** (green) — A service is accepting connections
- **Closed** (red) — Nothing listening on this port
- **Filtered** (yellow) — Firewall is silently dropping packets

Press `s` to start a scan.

## How It Works

NetScope reads network connection data directly from the operating system:

- **Linux**: Parses `/proc/net/tcp`, `/proc/net/tcp6`, `/proc/net/udp`, `/proc/net/udp6` — virtual files the kernel exposes with live connection data. Maps socket inodes to processes by scanning `/proc/<pid>/fd/`.
- **macOS**: Runs `netstat -anv` and parses the output to extract connections and PIDs.
- **Windows**: Runs `netstat -ano` and parses the output for connection and PID data.

Process names are resolved using the `sysinfo` crate for cross-platform compatibility.

The port scanner uses standard `TcpStream::connect_timeout()` — a safe TCP connect scan that requires no raw sockets or special privileges.

## Security

- **Local only** — The port scanner only targets `127.0.0.1`, never external hosts
- **Read-only** — Only reads system data, never modifies anything
- **No raw sockets** — Uses standard TCP connect, no `CAP_NET_RAW` needed
- **No network traffic** — Connection monitoring is purely passive (reads kernel data)

## Built With

- [Rust](https://www.rust-lang.org/) — Performance and safety
- [Ratatui](https://ratatui.rs/) — Terminal UI framework
- [Crossterm](https://github.com/crossterm-rs/crossterm) — Cross-platform terminal manipulation
- [Sysinfo](https://github.com/GuillaumeGomez/sysinfo) — System information

## License

MIT License - see [LICENSE](LICENSE) for details.

## Author

**Daniel Junior** ([@ghostface-bz](https://github.com/ghostface-bz))
