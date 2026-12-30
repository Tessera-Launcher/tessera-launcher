use std::net::IpAddr;
use std::time::Duration;

#[derive(Debug, PartialEq)]
pub struct Target {
    pub host: String,
    pub port: u16,
}

struct Record {
    priority: u16,
    weight: u16,
    target: Target,
}

fn best(records: Vec<Record>) -> Option<Target> {
    records
        .into_iter()
        .filter(|r| !r.target.host.is_empty() && r.target.port > 0)
        .min_by_key(|r| (r.priority, u16::MAX - r.weight))
        .map(|r| r.target)
}

pub fn applies(address: &str) -> bool {
    address.is_ascii()
        && address.contains('.')
        && !address.contains(':')
        && address.parse::<IpAddr>().is_err()
}

pub async fn lookup(host: &str, limit: Duration) -> Option<Target> {
    let name = format!("_minecraft._tcp.{}", host.trim_end_matches('.'));
    tokio::time::timeout(limit, system(name)).await.ok()?
}

#[cfg(windows)]
async fn system(name: String) -> Option<Target> {
    const NO_WINDOW: u32 = 0x0800_0000;
    let output = tokio::process::Command::new("nslookup")
        .args(["-type=SRV", &name])
        .creation_flags(NO_WINDOW)
        .kill_on_drop(true)
        .output()
        .await
        .ok()?;
    from_nslookup(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(any(windows, test))]
fn from_nslookup(output: &str) -> Option<Target> {
    let mut records = Vec::new();
    let (mut priority, mut weight, mut port) = (0, 0, 0);
    for line in output.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "priority" => priority = value.parse().unwrap_or(0),
            "weight" => weight = value.parse().unwrap_or(0),
            "port" => port = value.parse().unwrap_or(0),
            "svr hostname" => records.push(Record {
                priority,
                weight,
                target: Target {
                    host: value.trim_end_matches('.').to_string(),
                    port,
                },
            }),
            _ => {}
        }
    }
    best(records)
}

#[cfg(not(windows))]
async fn system(name: String) -> Option<Target> {
    let config = tokio::fs::read_to_string("/etc/resolv.conf").await.ok()?;
    let servers = config.lines().filter_map(|line| {
        let mut words = line.split_whitespace();
        (words.next()? == "nameserver")
            .then(|| words.next()?.parse::<IpAddr>().ok())
            .flatten()
    });
    for server in servers.take(3) {
        let query = ask((server, 53).into(), &name);
        if let Ok(Some(answer)) = tokio::time::timeout(Duration::from_secs(1), query).await {
            return best(answer);
        }
    }
    None
}

#[cfg(any(not(windows), test))]
async fn ask(server: std::net::SocketAddr, name: &str) -> Option<Vec<Record>> {
    let local = if server.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let socket = tokio::net::UdpSocket::bind(local).await.ok()?;
    socket.connect(server).await.ok()?;
    let id = std::time::UNIX_EPOCH.elapsed().ok()?.subsec_nanos() as u16;
    socket.send(&question(id, name)?).await.ok()?;
    let mut reply = [0; 1500];
    let length = socket.recv(&mut reply).await.ok()?;
    answers(id, &reply[..length])
}

#[cfg(any(not(windows), test))]
fn question(id: u16, name: &str) -> Option<Vec<u8>> {
    let mut packet = id.to_be_bytes().to_vec();
    packet.extend([1, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    for label in name.split('.') {
        let length = u8::try_from(label.len()).ok()?;
        if length == 0 || length > 63 {
            return None;
        }
        packet.push(length);
        packet.extend_from_slice(label.as_bytes());
    }
    packet.extend([0, 0, 33, 0, 1]);
    Some(packet)
}

#[cfg(any(not(windows), test))]
fn number(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

#[cfg(any(not(windows), test))]
fn read_name(data: &[u8], mut at: usize) -> Option<(String, usize)> {
    let mut labels = Vec::new();
    let mut end = None;
    for _ in 0..64 {
        let length = usize::from(*data.get(at)?);
        if length == 0 {
            return Some((labels.join("."), end.unwrap_or(at + 1)));
        }
        if length & 0xc0 == 0xc0 {
            end.get_or_insert(at + 2);
            at = usize::from(number(data, at)? & 0x3fff);
            continue;
        }
        let label = data.get(at + 1..at + 1 + length)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        at += 1 + length;
    }
    None
}

#[cfg(any(not(windows), test))]
fn answers(id: u16, data: &[u8]) -> Option<Vec<Record>> {
    let code = data.get(3)? & 0x0f;
    if number(data, 0)? != id || (code != 0 && code != 3) {
        return None;
    }
    let mut at = 12;
    for _ in 0..number(data, 4)? {
        at = read_name(data, at)?.1 + 4;
    }
    let mut records = Vec::new();
    for _ in 0..number(data, 6)? {
        at = read_name(data, at)?.1;
        let kind = number(data, at)?;
        let length = usize::from(number(data, at + 8)?);
        let body = at + 10;
        if kind == 33 {
            records.push(Record {
                priority: number(data, body)?,
                weight: number(data, body + 2)?,
                target: Target {
                    port: number(data, body + 4)?,
                    host: read_name(data, body + 6)?.0,
                },
            });
        }
        at = body + length;
    }
    Some(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(host: &str, port: u16) -> Option<Target> {
        Some(Target {
            host: host.into(),
            port,
        })
    }

    #[test]
    fn looks_up_only_plain_domains() {
        assert!(applies("example.com"));
        assert!(!applies("example.com:25565"));
        assert!(!applies("127.0.0.1"));
        assert!(!applies("localhost"));
    }

    #[test]
    fn reads_nslookup_output() {
        let output = "Server:  router\r\nAddress:  192.168.0.1\r\n\r\n\
            _minecraft._tcp.example.com\tSRV service location:\r\n\
            \t  priority       = 5\r\n\t  weight         = 1\r\n\
            \t  port           = 25570\r\n\t  svr hostname   = mc.example.com\r\n";
        assert_eq!(from_nslookup(output), target("mc.example.com", 25570));
        assert_eq!(from_nslookup("*** can't find it"), None);
    }

    #[tokio::test]
    async fn asks_dns_server() {
        let server = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let address = server.local_addr().unwrap();
        tokio::spawn(async move {
            let mut request = [0; 512];
            let (length, from) = server.recv_from(&mut request).await.unwrap();
            let mut reply = request[..length].to_vec();
            reply[2] = 0x81;
            reply[3] = 0x80;
            reply[7] = 2;
            for (priority, port, label) in [(10u16, 1u16, b"no"), (1, 25570, b"mc")] {
                reply.extend([0xc0, 12, 0, 33, 0, 1, 0, 0, 0, 60, 0, 11]);
                reply.extend(priority.to_be_bytes());
                reply.extend([0, 0]);
                reply.extend(port.to_be_bytes());
                reply.push(2);
                reply.extend_from_slice(label);
                reply.extend([0xc0, 28]);
            }
            server.send_to(&reply, from).await.unwrap();
        });
        let records = ask(address, "_minecraft._tcp.example.com").await.unwrap();
        assert_eq!(best(records), target("mc.example.com", 25570));
    }
}
