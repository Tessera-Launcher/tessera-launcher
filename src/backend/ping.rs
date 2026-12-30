use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::backend::srv;

const LIMIT: usize = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Status {
    pub ms: u32,
    pub players: Option<(u32, u32)>,
}

impl Status {
    pub fn label(&self) -> String {
        match self.players {
            Some((online, max)) => format!("{online}/{max} · {} ms", self.ms),
            None => format!("{} ms", self.ms),
        }
    }
}

#[derive(Deserialize)]
struct Response {
    players: Option<Players>,
    favicon: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Reply {
    pub status: Status,
    pub favicon: Option<Vec<u8>>,
}

fn favicon(data: &str) -> Option<Vec<u8>> {
    let encoded: String = data
        .strip_prefix("data:image/png;base64,")?
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    STANDARD.decode(encoded).ok()
}

#[derive(Deserialize)]
struct Players {
    online: u32,
    max: u32,
}

pub fn split_address(address: &str) -> (&str, u16) {
    if let Some(rest) = address.strip_prefix('[')
        && let Some((host, tail)) = rest.split_once(']')
    {
        let port = tail.strip_prefix(':').and_then(|p| p.parse().ok());
        return (host, port.unwrap_or(25565));
    }
    match address.split_once(':') {
        Some((host, port)) if !port.contains(':') => (host, port.parse().unwrap_or(25565)),
        _ => (address, 25565),
    }
}

pub async fn status(address: String, timeout: Duration) -> Option<Reply> {
    let (mut host, mut port) = split_address(&address);
    let record = if srv::applies(&address) {
        srv::lookup(&address, timeout).await
    } else {
        None
    };
    if let Some(record) = &record {
        (host, port) = (&record.host, record.port);
    }
    let started = Instant::now();
    let connect = TcpStream::connect((host, port));
    let mut stream = tokio::time::timeout(timeout, connect).await.ok()?.ok()?;
    let ms = u32::try_from(started.elapsed().as_millis()).ok()?;
    let response = tokio::time::timeout(timeout, ask(&mut stream, host, port))
        .await
        .ok()
        .flatten();
    let (players, icon) = match response {
        Some(response) => (
            response.players.map(|p| (p.online, p.max)),
            response.favicon.as_deref().and_then(favicon),
        ),
        None => (None, None),
    };
    Some(Reply {
        status: Status { ms, players },
        favicon: icon,
    })
}

fn varint(buffer: &mut Vec<u8>, mut value: u32) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            buffer.push(byte);
            return;
        }
        buffer.push(byte | 0x80);
    }
}

async fn read_varint(stream: &mut TcpStream) -> Option<usize> {
    let mut value = 0_usize;
    for shift in 0..5 {
        let byte = stream.read_u8().await.ok()?;
        value |= usize::from(byte & 0x7f) << (7 * shift);
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

fn take_varint(data: &mut &[u8]) -> Option<usize> {
    let mut value = 0_usize;
    for shift in 0..5 {
        let (&byte, rest) = data.split_first()?;
        *data = rest;
        value |= usize::from(byte & 0x7f) << (7 * shift);
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

async fn ask(stream: &mut TcpStream, host: &str, port: u16) -> Option<Response> {
    let mut handshake = vec![0];
    varint(&mut handshake, u32::MAX);
    varint(&mut handshake, u32::try_from(host.len()).ok()?);
    handshake.extend_from_slice(host.as_bytes());
    handshake.extend_from_slice(&port.to_be_bytes());
    handshake.push(1);

    let mut packet = Vec::new();
    varint(&mut packet, u32::try_from(handshake.len()).ok()?);
    packet.extend(handshake);
    packet.extend([1, 0]);
    stream.write_all(&packet).await.ok()?;

    let length = read_varint(stream).await?;
    if length > LIMIT {
        return None;
    }
    let mut body = vec![0; length];
    stream.read_exact(&mut body).await.ok()?;
    let mut data = body.as_slice();
    take_varint(&mut data)?;
    let size = take_varint(&mut data)?;
    serde_json::from_slice(data.get(..size)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_addresses() {
        assert_eq!(
            split_address("play.example.com"),
            ("play.example.com", 25565)
        );
        assert_eq!(split_address("host:25570"), ("host", 25570));
        assert_eq!(split_address("[::1]:7"), ("::1", 7));
        assert_eq!(split_address("::1"), ("::1", 25565));
    }

    #[tokio::test]
    async fn reads_status_from_server() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 64];
            let _ = socket.read(&mut request).await;
            let json = br#"{"players":{"online":12,"max":100},"favicon":"data:image/png;base64,aGVs\nbG8="}"#;
            let mut body = vec![0];
            varint(&mut body, json.len() as u32);
            body.extend_from_slice(json);
            let mut packet = Vec::new();
            varint(&mut packet, body.len() as u32);
            packet.extend(body);
            socket.write_all(&packet).await.unwrap();
        });
        let reply = status(format!("127.0.0.1:{port}"), Duration::from_secs(3))
            .await
            .unwrap();
        assert_eq!(reply.status.players, Some((12, 100)));
        assert_eq!(reply.favicon.as_deref(), Some(&b"hello"[..]));
    }
}
