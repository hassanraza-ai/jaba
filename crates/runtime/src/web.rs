//! HTTP client and single-request loopback JSON service.
use super::*;
use crate::{
    network::{Timed, err, limit, remaining},
    standard::{Answer, BAD, RANGE, list, string},
    systems::{LIMIT, bounded, duration, texts},
};
use Data::{Array, Int, Text};
use jaba_catalog::Operation::{self, *};
use std::{
    io::{self, Read},
    net::{SocketAddr, TcpListener},
    time::{Duration, Instant},
};
fn request(url: &str, params: &Data, ms: i64, max: usize) -> Answer {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(duration(ms)?))
        .proxy(None)
        .max_redirects(4)
        .http_status_as_error(false)
        .build();
    let agent = config.new_agent();
    let mut response = match params {
        Array(xs) if xs.len() <= 64 => {
            let mut req = agent.get(url);
            for h in texts(xs)? {
                let (name, value) = h.split_once(':').ok_or("HTTP — ناسم سرليک")?;
                if h.len() > 8192
                    || matches!(
                        name.to_ascii_lowercase().as_str(),
                        "host" | "connection" | "content-length" | "transfer-encoding"
                    )
                {
                    return Err("HTTP — ناسم سرليک".into());
                }
                req = req.header(name, value.trim());
            }
            req.call()
        }
        Text(s) if s.len() <= LIMIT => agent
            .post(url)
            .header("Content-Type", "text/plain; charset=utf-8")
            .send(s.as_ref()),
        _ => return Err(RANGE.into()),
    }
    .map_err(err)?;
    let status = response.status().as_u16().to_string();
    let mut headers = String::new();
    for (k, v) in response.headers() {
        headers.push_str(&format!("{k}: {}\n", v.to_str().map_err(err)?))
    }
    let body = bounded(response.body_mut().as_reader(), max).map_err(err)?;
    Ok(list([
        string(status),
        string(String::from_utf8(body).map_err(err)?),
        string(headers),
    ]))
}

enum Reply {
    Found(usize),
    Error(i64),
}

fn inspect(io: &mut Timed, routes: &[&str]) -> io::Result<Reply> {
    let mut input = [0_u8; 16384];
    let mut used = 0;
    loop {
        let n = io.read(&mut input[used..])?;
        if n == 0 {
            return Ok(Reply::Error(400));
        }
        used += n;
        let mut fields = [httparse::EMPTY_HEADER; 64];
        let mut req = httparse::Request::new(&mut fields);
        match req.parse(&input[..used]) {
            Ok(httparse::Status::Complete(_)) => {
                if req.headers.iter().any(|h| {
                    h.name.eq_ignore_ascii_case("Transfer-Encoding")
                        || (h.name.eq_ignore_ascii_case("Content-Length") && h.value != b"0")
                }) {
                    return Ok(Reply::Error(413));
                }
                if req.method != Some("GET") {
                    return Ok(Reply::Error(405));
                }
                let path = req.path.and_then(|p| p.split('?').next()).unwrap_or("");
                return Ok(match routes.iter().position(|&route| route == path) {
                    Some(index) => Reply::Found(index),
                    None => Reply::Error(404),
                });
            }
            Ok(httparse::Status::Partial) if used == input.len() => return Ok(Reply::Error(431)),
            Ok(httparse::Status::Partial) => (),
            Err(_) => return Ok(Reply::Error(400)),
        }
    }
}
fn serve(
    address: SocketAddr,
    routes: &[&str],
    bodies: &[&str],
    timeout: Duration,
) -> io::Result<i64> {
    if !address.ip().is_loopback()
        || routes.len() != bodies.len()
        || !(1..=32).contains(&routes.len())
    {
        return Err(io::Error::other("HTTP — ځايي پته او لار وليکه"));
    }
    let mut left = LIMIT;
    for (i, (&route, &body)) in routes.iter().zip(bodies).enumerate() {
        if !route.starts_with('/')
            || route.len() > 8192
            || route.contains(['?', '#', '\n', '\r', ' '])
            || routes[..i].contains(&route)
        {
            return Err(io::Error::other("HTTP — لار وګوره"));
        }
        left = left
            .checked_sub(body.len())
            .ok_or_else(|| io::Error::other(RANGE))?;
        crate::formats::json(body).map_err(io::Error::other)?;
    }
    let listener = TcpListener::bind(address)?;
    listener.set_nonblocking(true)?;
    let end = Instant::now() + timeout;
    let mut stream = loop {
        remaining(end)?;
        match listener.accept() {
            Ok((socket, _)) => {
                socket.set_nonblocking(false)?;
                break Timed(socket, end);
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                if crate::tasks::running() {
                    crate::tasks::yield_task(true)
                } else {
                    std::thread::sleep(Duration::from_millis(2))
                }
            }
            Err(e) => return Err(e),
        }
    };
    let (status, payload) = match inspect(&mut stream, routes)? {
        Reply::Found(i) => (200, bodies[i].to_owned()),
        Reply::Error(code) => (code, format!("{{\"status\":{code}}}")),
    };
    let phrase = match status {
        200 => "OK",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Content Too Large",
        431 => "Request Header Fields Too Large",
        _ => "Bad Request",
    };
    write!(
        stream,
        "HTTP/1.1 {status} {phrase}\r\nContent-Type: application/json; charset=utf-8\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
        payload.len()
    )?;
    stream.write_all(payload.as_bytes())?;
    Ok(status)
}
pub(super) fn execute(op: Operation, args: &[Data]) -> Answer {
    match (op, args) {
        (HttpGet | HttpPost, [Text(url), params, Int(ms), Int(n)]) => {
            request(url, params, *ms, limit(*n)?)
        }
        (Serve, [Text(addr), Text(route), Text(body), Int(ms)]) => {
            let address = addr.parse().map_err(err)?;
            serve(address, &[route], &[body], duration(*ms)?)
                .map(Int)
                .map_err(err)
        }
        (Routes, [Text(addr), Array(paths), Array(bodies), Int(ms)]) => {
            if paths.len() > 32 || bodies.len() != paths.len() {
                return Err(RANGE.into());
            }
            let address = addr.parse().map_err(err)?;
            let routes = texts(paths)?;
            let payloads = texts(bodies)?;
            serve(address, &routes, &payloads, duration(*ms)?)
                .map(Int)
                .map_err(err)
        }
        _ => Err(BAD.into()),
    }
}
