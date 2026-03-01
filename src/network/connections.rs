use std::collections::HashMap;
use std::net::IpAddr;

#[cfg(not(target_os = "linux"))]
use std::process::Command;

use sysinfo::System;

#[derive(Clone, Debug)]
pub struct ConnectionInfo {
    pub protocol: String,
    pub local_addr: IpAddr,
    pub local_port: u16,
    pub remote_addr: Option<IpAddr>,
    pub remote_port: Option<u16>,
    pub state: String,
    pub pid: Option<u32>,
    pub process_name: String,
}

// ──────────────────────────────────────────────────
// Linux implementation: reads /proc/net/ directly
// ──────────────────────────────────────────────────
#[cfg(target_os = "linux")]
mod platform {
    use super::*;
    use std::fs;
    use std::net::{Ipv4Addr, Ipv6Addr};

    fn tcp_state_from_hex(hex: &str) -> &'static str {
        match hex {
            "01" => "ESTABLISHED",
            "02" => "SYN_SENT",
            "03" => "SYN_RECV",
            "04" => "FIN_WAIT1",
            "05" => "FIN_WAIT2",
            "06" => "TIME_WAIT",
            "07" => "CLOSE",
            "08" => "CLOSE_WAIT",
            "09" => "LAST_ACK",
            "0A" => "LISTEN",
            "0B" => "CLOSING",
            _ => "UNKNOWN",
        }
    }

    fn parse_addr_v4(s: &str) -> Option<(IpAddr, u16)> {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 2 {
            return None;
        }
        let ip_hex = u32::from_str_radix(parts[0], 16).ok()?;
        let port = u16::from_str_radix(parts[1], 16).ok()?;
        let ip = Ipv4Addr::new(
            (ip_hex & 0xFF) as u8,
            ((ip_hex >> 8) & 0xFF) as u8,
            ((ip_hex >> 16) & 0xFF) as u8,
            ((ip_hex >> 24) & 0xFF) as u8,
        );
        Some((IpAddr::V4(ip), port))
    }

    fn parse_addr_v6(s: &str) -> Option<(IpAddr, u16)> {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 2 {
            return None;
        }
        let hex = parts[0];
        let port = u16::from_str_radix(parts[1], 16).ok()?;
        if hex.len() != 32 {
            return None;
        }
        let mut octets = [0u8; 16];
        for i in 0..4 {
            let word = u32::from_str_radix(&hex[i * 8..(i + 1) * 8], 16).ok()?;
            let base = i * 4;
            octets[base] = (word & 0xFF) as u8;
            octets[base + 1] = ((word >> 8) & 0xFF) as u8;
            octets[base + 2] = ((word >> 16) & 0xFF) as u8;
            octets[base + 3] = ((word >> 24) & 0xFF) as u8;
        }
        Some((IpAddr::V6(Ipv6Addr::from(octets)), port))
    }

    fn build_inode_pid_map(pid_names: &HashMap<u32, String>) -> HashMap<u64, (u32, String)> {
        let mut map = HashMap::new();
        let proc_dir = match fs::read_dir("/proc") {
            Ok(d) => d,
            Err(_) => return map,
        };

        for entry in proc_dir.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            let pid: u32 = match name_str.parse() {
                Ok(p) => p,
                Err(_) => continue,
            };

            let fd_path = format!("/proc/{}/fd", pid);
            let fd_dir = match fs::read_dir(&fd_path) {
                Ok(d) => d,
                Err(_) => continue,
            };

            let proc_name = pid_names
                .get(&pid)
                .cloned()
                .unwrap_or_else(|| "-".to_string());

            for fd_entry in fd_dir.flatten() {
                let link = match fs::read_link(fd_entry.path()) {
                    Ok(l) => l,
                    Err(_) => continue,
                };
                let link_str = link.to_string_lossy().to_string();
                if let Some(inode_str) = link_str
                    .strip_prefix("socket:[")
                    .and_then(|s| s.strip_suffix(']'))
                {
                    if let Ok(inode) = inode_str.parse::<u64>() {
                        map.insert(inode, (pid, proc_name.clone()));
                    }
                }
            }
        }

        map
    }

    fn parse_proc_net_file(
        path: &str,
        protocol: &str,
        is_tcp: bool,
        is_v6: bool,
        inode_map: &HashMap<u64, (u32, String)>,
    ) -> Vec<ConnectionInfo> {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };

        let parse_fn = if is_v6 { parse_addr_v6 } else { parse_addr_v4 };

        content
            .lines()
            .skip(1)
            .filter_map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                if fields.len() < 10 {
                    return None;
                }

                let (local_addr, local_port) = parse_fn(fields[1])?;
                let (remote_addr, remote_port) = parse_fn(fields[2])?;

                let state = if is_tcp {
                    tcp_state_from_hex(fields[3]).to_string()
                } else {
                    "STATELESS".to_string()
                };

                let inode: u64 = fields[9].parse().unwrap_or(0);
                let (pid, process_name) = inode_map
                    .get(&inode)
                    .cloned()
                    .unwrap_or((0, "-".to_string()));
                let pid = if pid > 0 { Some(pid) } else { None };

                let (r_addr, r_port) = if is_tcp {
                    (Some(remote_addr), Some(remote_port))
                } else if remote_port == 0 {
                    (None, None)
                } else {
                    (Some(remote_addr), Some(remote_port))
                };

                Some(ConnectionInfo {
                    protocol: protocol.to_string(),
                    local_addr,
                    local_port,
                    remote_addr: r_addr,
                    remote_port: r_port,
                    state,
                    pid,
                    process_name,
                })
            })
            .collect()
    }

    pub fn fetch_connections_platform(pid_names: &HashMap<u32, String>) -> Vec<ConnectionInfo> {
        let inode_map = build_inode_pid_map(pid_names);
        let mut connections = Vec::new();

        connections.extend(parse_proc_net_file("/proc/net/tcp", "TCP", true, false, &inode_map));
        connections.extend(parse_proc_net_file("/proc/net/tcp6", "TCP6", true, true, &inode_map));
        connections.extend(parse_proc_net_file("/proc/net/udp", "UDP", false, false, &inode_map));
        connections.extend(parse_proc_net_file("/proc/net/udp6", "UDP6", false, true, &inode_map));

        connections
    }
}

// ──────────────────────────────────────────────────
// macOS implementation: parses `netstat -anv` output
// ──────────────────────────────────────────────────
#[cfg(target_os = "macos")]
mod platform {
    use super::*;

    pub fn fetch_connections_platform(pid_names: &HashMap<u32, String>) -> Vec<ConnectionInfo> {
        let output = match Command::new("netstat").args(["-anv", "-p", "tcp"]).output() {
            Ok(o) => o,
            Err(_) => return Vec::new(),
        };
        let tcp_out = String::from_utf8_lossy(&output.stdout).to_string();

        let output = match Command::new("netstat").args(["-anv", "-p", "udp"]).output() {
            Ok(o) => o,
            Err(_) => return Vec::new(),
        };
        let udp_out = String::from_utf8_lossy(&output.stdout).to_string();

        let mut connections = Vec::new();
        connections.extend(parse_macos_netstat(&tcp_out, "TCP", true, pid_names));
        connections.extend(parse_macos_netstat(&udp_out, "UDP", false, pid_names));
        connections
    }

    fn parse_macos_netstat(
        output: &str,
        proto_label: &str,
        is_tcp: bool,
        pid_names: &HashMap<u32, String>,
    ) -> Vec<ConnectionInfo> {
        output
            .lines()
            .filter(|line| line.starts_with("tcp") || line.starts_with("udp"))
            .filter_map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                if fields.len() < 6 {
                    return None;
                }

                let proto = if fields[0].contains('6') {
                    format!("{}6", proto_label)
                } else {
                    proto_label.to_string()
                };

                let (local_addr, local_port) = parse_addr_str(fields[3])?;
                let (remote_addr, remote_port) = parse_addr_str(fields[4]).ok().flatten()
                    .map(|(a, p)| (Some(a), Some(p)))
                    .unwrap_or((None, None));

                let state = if is_tcp && fields.len() > 5 {
                    fields[5].to_uppercase()
                } else {
                    "STATELESS".to_string()
                };

                // macOS netstat -v shows PID in last column
                let pid: Option<u32> = fields.last().and_then(|s| s.parse().ok());
                let process_name = pid
                    .and_then(|p| pid_names.get(&p))
                    .cloned()
                    .unwrap_or_else(|| "-".to_string());

                Some(ConnectionInfo {
                    protocol: proto,
                    local_addr,
                    local_port,
                    remote_addr,
                    remote_port,
                    state,
                    pid,
                    process_name,
                })
            })
            .collect()
    }

    fn parse_addr_str(s: &str) -> Option<(IpAddr, u16)> {
        // Format: "192.168.1.1.443" or "*.80" or "::1.443"
        if s == "*.*" {
            return None;
        }
        if let Some(dot_pos) = s.rfind('.') {
            let port: u16 = s[dot_pos + 1..].parse().ok()?;
            let addr_str = &s[..dot_pos];
            let addr_str = if addr_str == "*" { "0.0.0.0" } else { addr_str };
            let addr: IpAddr = addr_str.parse().ok()?;
            Some((addr, port))
        } else {
            None
        }
    }
}

// ──────────────────────────────────────────────────
// Windows implementation: parses `netstat -ano` output
// ──────────────────────────────────────────────────
#[cfg(target_os = "windows")]
mod platform {
    use super::*;

    pub fn fetch_connections_platform(pid_names: &HashMap<u32, String>) -> Vec<ConnectionInfo> {
        let output = match Command::new("netstat").args(["-ano"]).output() {
            Ok(o) => o,
            Err(_) => return Vec::new(),
        };
        let text = String::from_utf8_lossy(&output.stdout).to_string();

        text.lines()
            .filter(|line| {
                let trimmed = line.trim();
                trimmed.starts_with("TCP") || trimmed.starts_with("UDP")
            })
            .filter_map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                if fields.len() < 4 {
                    return None;
                }

                let protocol = fields[0].to_uppercase();
                let is_tcp = protocol.starts_with("TCP");

                let (local_addr, local_port) = parse_windows_addr(fields[1])?;

                let (remote_addr, remote_port) = if is_tcp {
                    parse_windows_addr(fields[2])
                        .map(|(a, p)| (Some(a), Some(p)))
                        .unwrap_or((None, None))
                } else {
                    (None, None)
                };

                let (state, pid_field) = if is_tcp {
                    let state = if fields.len() > 3 {
                        fields[3].to_uppercase()
                    } else {
                        "UNKNOWN".to_string()
                    };
                    let pid_f = if fields.len() > 4 { fields[4] } else { "0" };
                    (state, pid_f)
                } else {
                    ("STATELESS".to_string(), if fields.len() > 3 { fields[3] } else { "0" })
                };

                let pid: Option<u32> = pid_field.parse().ok().filter(|&p| p > 0);
                let process_name = pid
                    .and_then(|p| pid_names.get(&p))
                    .cloned()
                    .unwrap_or_else(|| "-".to_string());

                Some(ConnectionInfo {
                    protocol,
                    local_addr,
                    local_port,
                    remote_addr,
                    remote_port,
                    state,
                    pid,
                    process_name,
                })
            })
            .collect()
    }

    fn parse_windows_addr(s: &str) -> Option<(IpAddr, u16)> {
        // Format: "192.168.1.1:443" or "[::1]:443" or "0.0.0.0:0"
        if s.starts_with('[') {
            // IPv6: [::1]:port
            let bracket_end = s.find(']')?;
            let addr_str = &s[1..bracket_end];
            let port_str = &s[bracket_end + 2..]; // skip ]:
            let addr: IpAddr = addr_str.parse().ok()?;
            let port: u16 = port_str.parse().ok()?;
            Some((addr, port))
        } else {
            // IPv4: addr:port
            let colon = s.rfind(':')?;
            let addr_str = &s[..colon];
            let port_str = &s[colon + 1..];
            let addr: IpAddr = addr_str.parse().ok()?;
            let port: u16 = port_str.parse().ok()?;
            Some((addr, port))
        }
    }
}

// ──────────────────────────────────────────────────
// Public API
// ──────────────────────────────────────────────────
pub fn fetch_connections() -> Vec<ConnectionInfo> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let pid_names: HashMap<u32, String> = sys
        .processes()
        .iter()
        .map(|(pid, proc_info)| (pid.as_u32(), proc_info.name().to_string_lossy().to_string()))
        .collect();

    platform::fetch_connections_platform(&pid_names)
}
