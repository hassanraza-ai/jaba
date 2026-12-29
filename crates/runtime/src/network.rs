use super::*;
use crate::{
    standard::{Answer, BAD, RANGE, list, maybe, string},
    systems::{LIMIT, bounded, duration},
};
use Data::{Array, Int, Text};
use jaba_catalog::Operation::{self, *};
use std::{
    io::{self, Read},
    net::{Shutdown, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket},
    time::{Duration, Instant},
};
use tungstenite::{Message, protocol::WebSocketConfig};
use url::Url;

pub(super) fn limit(n: i64) -> Result<usize, String> {
    if !(1..=LIMIT as i64).contains(&n) {
        Err(RANGE.into())
    } else {
        Ok(n as usize)
    }
}
pub(super) fn err(e: impl std::fmt::Display) -> String {
    format!("شبکه — {e}")
}
pub(super) fn remaining(end: Instant) -> io::Result<Duration> {
    if crate::tasks::cancelled() {
        return Err(io::Error::other("کار لغوه شو"));
    }
    end.checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "مهلت ختم شو"))
}
// Do not keep a worker pinned on a slow socket while other tasks wait.
fn socket_wait(
    end: Instant,
    mut operation: impl FnMut(Duration) -> io::Result<usize>,
) -> io::Result<usize> {
    loop {
        let remaining = remaining(end)?;
        let slice = if crate::tasks::running() {
            remaining.min(Duration::from_millis(5))
        } else {
            remaining
        };
        match operation(slice) {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) && crate::tasks::running() =>
            {
                crate::tasks::yield_task(true)
            }
            other => return other,
        }
    }
}
pub(super) struct Timed(pub TcpStream, pub Instant);
impl Read for Timed {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        socket_wait(self.1, |part| {
            self.0.set_read_timeout(Some(part))?;
            self.0.read(b)
        })
    }
}
impl Write for Timed {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        socket_wait(self.1, |part| {
            self.0.set_write_timeout(Some(part))?;
            self.0.write(b)
        })
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}
fn parse(s: &str) -> Result<SocketAddr, String> {
    s.parse().map_err(err)
}
fn exchange(op: Operation, addr: SocketAddr, s: &str, ms: i64, max: usize) -> io::Result<Vec<u8>> {
    let timeout = duration(ms).map_err(io::Error::other)?;
    let end = Instant::now() + timeout;
    if s.len() > LIMIT {
        return Err(io::Error::other(RANGE));
    }
    if op == Tcp {
        let mut channel = Timed(TcpStream::connect_timeout(&addr, timeout)?, end);
        channel.write_all(s.as_bytes())?;
        channel.0.shutdown(Shutdown::Write)?;
        bounded(channel, max)
    } else {
        let client = UdpSocket::bind(if addr.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        })?;
        client.connect(addr)?;
        client.set_write_timeout(Some(remaining(end)?))?;
        client.send(s.as_bytes())?;

        let mut buf = vec![0; (max + 1).min(65536)];
        let n = socket_wait(end, |part| {
            client.set_read_timeout(Some(part))?;
            client.recv(&mut buf)
        })?;
        if n > max {
            return Err(io::Error::other(RANGE));
        }
        buf.truncate(n);
        Ok(buf)
    }
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (Address, [Text(s)]) => Ok(string(parse(s)?.to_string())),
        (Resolve, [Text(s)]) => Ok(list(
            s.to_socket_addrs()
                .map_err(err)?
                .take(256)
                .map(|a| string(a.to_string())),
        )),
        (Tcp | Udp, [Text(addr), Text(data), Int(ms), Int(n)]) => {
            let body = exchange(op, parse(addr)?, data, *ms, limit(*n)?).map_err(err)?;
            String::from_utf8(body).map(string).map_err(err)
        }
        (UrlJoin, [Text(s), Text(segment)]) => Ok(string(
            Url::parse(s)
                .and_then(|base| base.join(segment))
                .map_err(err)?
                .to_string(),
        )),
        (UrlAdd, [Text(s), Text(k), Text(v)]) => {
            let mut url = Url::parse(s).map_err(err)?;
            url.query_pairs_mut().append_pair(k, v);
            Ok(string(url.to_string()))
        }
        (UrlRead, [Text(s), Text(key)]) => {
            let url = Url::parse(s).map_err(err)?;
            Ok(maybe(
                url.query_pairs()
                    .find(|(k, _)| k == key.as_ref())
                    .map(|(_, v)| string(v.into_owned())),
            ))
        }
        _ => Err(BAD.into()),
    }
}
pub(super) fn socket(op: Operation, args: &[Data]) -> Answer {
    let [Text(url), body, Int(ms), Int(n)] = args else {
        return Err(BAD.into());
    };
    let timeout = duration(*ms)?;
    let max = limit(*n)?;
    let target = Url::parse(url).map_err(err)?;
    let addr = target
        .socket_addrs(|| None)
        .map_err(err)?
        .into_iter()
        .next()
        .ok_or(BAD)?;
    if target.scheme() != "ws" || !addr.ip().is_loopback() {
        return Err("WebSocket — يوازې ځايي پته".into());
    }
    let msg = match body {
        Text(s) if s.len() <= LIMIT => Message::text(s.to_string()),
        Array(xs) => Message::binary(crate::binary::bytes(xs)?),
        _ => return Err(RANGE.into()),
    };
    let config = WebSocketConfig::default()
        .max_frame_size(Some(max))
        .max_message_size(Some(max));
    let end = Instant::now() + timeout;
    let io = Timed(
        TcpStream::connect_timeout(&addr, timeout).map_err(err)?,
        end,
    );
    let (mut ws, _) =
        tungstenite::client::client_with_config(url.as_ref(), io, Some(config)).map_err(err)?;
    ws.send(msg).map_err(err)?;
    loop {
        match ws.read().map_err(err)? {
            Message::Text(s) if op == WsText => {
                let _ = ws.close(None);
                return Ok(list([string("text"), string(s.as_str())]));
            }
            Message::Binary(b) if op == WsBinary => {
                let _ = ws.close(None);
                return crate::binary::array(b.to_vec());
            }
            Message::Close(frame) => {
                let _ = ws.flush();
                let code = frame
                    .map(|f| u16::from(f.code).to_string())
                    .unwrap_or_default();
                return if op == WsText {
                    Ok(list([string("close"), string(code)]))
                } else {
                    Err(format!("WebSocket close {code}"))
                };
            }
            Message::Ping(_) | Message::Pong(_) => ws.flush().map_err(err)?,
            _ => return Err(BAD.into()),
        }
    }
}
