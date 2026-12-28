//! Проверка серверов по протоколу Server List Ping: задержка и число игроков.
//! SRV-записи не учитываются.

use std::time::{Duration, Instant};

use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const TIMEOUT: Duration = Duration::from_secs(3);
/// Больше этого честный сервер не присылает (значок + описание).
const LIMIT: usize = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Status {
    pub ms: u32,
    /// Игроки сейчас и максимум; `None`, если порт открыт, но статус не отдан.
    pub players: Option<(u32, u32)>,
}

impl Status {
    /// «12/100 · 35 ms» или только задержка.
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
}

#[derive(Deserialize)]
struct Players {
    online: u32,
    max: u32,
}

/// Разбирает `host`, `host:port` и `[ipv6]:port`.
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

/// `None`, если к серверу не подключиться.
pub async fn status(address: String) -> Option<Status> {
    let (host, port) = split_address(&address);
    let started = Instant::now();
    let connect = TcpStream::connect((host, port));
    let mut stream = tokio::time::timeout(TIMEOUT, connect).await.ok()?.ok()?;
    let ms = u32::try_from(started.elapsed().as_millis()).ok()?;
    let players = tokio::time::timeout(TIMEOUT, ask(&mut stream, host, port))
        .await
        .ok()
        .flatten();
    Some(Status { ms, players })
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

async fn ask(stream: &mut TcpStream, host: &str, port: u16) -> Option<(u32, u32)> {
    // Рукопожатие: id 0, версия протокола -1 («любая»), адрес, порт, статус.
    let mut handshake = vec![0];
    varint(&mut handshake, u32::MAX);
    varint(&mut handshake, u32::try_from(host.len()).ok()?);
    handshake.extend_from_slice(host.as_bytes());
    handshake.extend_from_slice(&port.to_be_bytes());
    handshake.push(1);

    let mut packet = Vec::new();
    varint(&mut packet, u32::try_from(handshake.len()).ok()?);
    packet.extend(handshake);
    // Пустой запрос статуса.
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
    let response: Response = serde_json::from_slice(data.get(..size)?).ok()?;
    response.players.map(|p| (p.online, p.max))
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
            let json = br#"{"players":{"online":12,"max":100},"description":"hi"}"#;
            let mut body = vec![0];
            varint(&mut body, json.len() as u32);
            body.extend_from_slice(json);
            let mut packet = Vec::new();
            varint(&mut packet, body.len() as u32);
            packet.extend(body);
            socket.write_all(&packet).await.unwrap();
        });
        let status = status(format!("127.0.0.1:{port}")).await.unwrap();
        assert_eq!(status.players, Some((12, 100)));
    }
}
