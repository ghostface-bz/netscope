use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub enum PortStatus {
    Open,
    Closed,
    Filtered,
}

impl std::fmt::Display for PortStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PortStatus::Open => write!(f, "OPEN"),
            PortStatus::Closed => write!(f, "CLOSED"),
            PortStatus::Filtered => write!(f, "FILTERED"),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ScanResult {
    pub port: u16,
    pub status: PortStatus,
    pub service: String,
}

/// Scan a single port on localhost using TCP connect
fn scan_port(port: u16, timeout: Duration) -> PortStatus {
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    match TcpStream::connect_timeout(&addr, timeout) {
        Ok(_) => PortStatus::Open,
        Err(e) => {
            let msg = e.to_string();
            if msg.contains("refused") {
                PortStatus::Closed
            } else if msg.contains("timed out") {
                PortStatus::Filtered
            } else {
                PortStatus::Closed
            }
        }
    }
}

/// Scan a range of ports on localhost
#[allow(dead_code)]
pub fn scan_ports(
    start: u16,
    end: u16,
    service_lookup: &dyn Fn(u16) -> String,
) -> Vec<ScanResult> {
    let timeout = Duration::from_millis(200);
    let mut results = Vec::new();

    for port in start..=end {
        let status = scan_port(port, timeout);
        results.push(ScanResult {
            port,
            status,
            service: service_lookup(port),
        });
    }

    results
}

/// Scan only well-known / common ports for a faster scan
pub fn scan_common_ports(service_lookup: &dyn Fn(u16) -> String) -> Vec<ScanResult> {
    let common: Vec<u16> = vec![
        21, 22, 23, 25, 53, 80, 110, 111, 135, 139, 143, 443, 445, 465, 514, 587, 631, 636,
        993, 995, 1080, 1194, 1433, 1521, 1723, 2049, 3000, 3306, 3389, 4369, 5000, 5060,
        5222, 5432, 5672, 5900, 6379, 6443, 6667, 8080, 8443, 8888, 9090, 9092, 9200, 9418,
        11211, 27017,
    ];

    let timeout = Duration::from_millis(200);
    let mut results = Vec::new();

    for port in common {
        let status = scan_port(port, timeout);
        results.push(ScanResult {
            port,
            status,
            service: service_lookup(port),
        });
    }

    results
}
