use std::collections::HashMap;

pub struct ServiceMap {
    map: HashMap<u16, &'static str>,
}

impl ServiceMap {
    pub fn new() -> Self {
        let mut map = HashMap::new();
        // Well-known ports
        map.insert(1, "tcpmux");
        map.insert(7, "echo");
        map.insert(20, "ftp-data");
        map.insert(21, "ftp");
        map.insert(22, "ssh");
        map.insert(23, "telnet");
        map.insert(25, "smtp");
        map.insert(43, "whois");
        map.insert(53, "dns");
        map.insert(67, "dhcp-s");
        map.insert(68, "dhcp-c");
        map.insert(69, "tftp");
        map.insert(80, "http");
        map.insert(88, "kerberos");
        map.insert(110, "pop3");
        map.insert(111, "rpc");
        map.insert(119, "nntp");
        map.insert(123, "ntp");
        map.insert(135, "msrpc");
        map.insert(137, "netbios-ns");
        map.insert(138, "netbios-dg");
        map.insert(139, "netbios-ss");
        map.insert(143, "imap");
        map.insert(161, "snmp");
        map.insert(162, "snmp-trap");
        map.insert(179, "bgp");
        map.insert(194, "irc");
        map.insert(389, "ldap");
        map.insert(443, "https");
        map.insert(445, "smb");
        map.insert(465, "smtps");
        map.insert(514, "syslog");
        map.insert(515, "lpr");
        map.insert(520, "rip");
        map.insert(523, "ibm-db2");
        map.insert(546, "dhcpv6-c");
        map.insert(547, "dhcpv6-s");
        map.insert(554, "rtsp");
        map.insert(587, "submission");
        map.insert(631, "ipp");
        map.insert(636, "ldaps");
        map.insert(873, "rsync");
        map.insert(902, "vmware");
        map.insert(993, "imaps");
        map.insert(995, "pop3s");
        map.insert(1080, "socks");
        map.insert(1194, "openvpn");
        map.insert(1433, "mssql");
        map.insert(1434, "mssql-m");
        map.insert(1521, "oracle");
        map.insert(1723, "pptp");
        map.insert(1883, "mqtt");
        map.insert(2049, "nfs");
        map.insert(2181, "zookeeper");
        map.insert(2375, "docker");
        map.insert(2376, "docker-s");
        map.insert(3000, "grafana");
        map.insert(3306, "mysql");
        map.insert(3389, "rdp");
        map.insert(4369, "epmd");
        map.insert(5000, "upnp");
        map.insert(5060, "sip");
        map.insert(5222, "xmpp");
        map.insert(5432, "postgres");
        map.insert(5672, "amqp");
        map.insert(5900, "vnc");
        map.insert(6379, "redis");
        map.insert(6443, "k8s-api");
        map.insert(6667, "irc");
        map.insert(8080, "http-alt");
        map.insert(8443, "https-alt");
        map.insert(8888, "http-alt2");
        map.insert(9090, "prometheus");
        map.insert(9092, "kafka");
        map.insert(9200, "elastic");
        map.insert(9418, "git");
        map.insert(11211, "memcached");
        map.insert(27017, "mongodb");
        map.insert(27018, "mongodb-s");
        map.insert(28017, "mongodb-w");
        map.insert(50000, "db2");
        Self { map }
    }

    pub fn lookup(&self, port: u16) -> &str {
        self.map.get(&port).copied().unwrap_or("unknown")
    }
}
