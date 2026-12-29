//! LSP over stdin/stdout. Positions on the wire use UTF-16 code units.
//! Edits live in memory. Analysis uses the same front end as "wagora".
use super::*;
use jaba_source::{Token, ident};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{BufRead, Write},
    path::Path,
};

fn pos(src: &str, p: usize) -> Value {
    let prefix = &src[..p];
    let line = prefix.bytes().filter(|c| *c == b'\n').count();
    let ch = prefix
        .rsplit('\n')
        .next()
        .unwrap_or("")
        .encode_utf16()
        .count();
    json!({"line":line,"character":ch})
}
fn offset(src: &str, q: &Value) -> Option<usize> {
    let line = q["line"].as_u64()? as usize;
    let column = q["character"].as_u64()? as usize;
    let start = if line == 0 {
        0
    } else {
        src.match_indices('\n').nth(line - 1)?.0 + 1
    };
    let mut units = 0;
    for (i, c) in src[start..].char_indices() {
        if units == column {
            return Some(start + i);
        }
        if c == '\n' || units > column {
            return None;
        }
        units += c.len_utf16()
    }
    (units == column).then_some(src.len())
}
fn span(src: &str, start: usize, end: usize) -> Value {
    json!({"start":pos(src,start),"end":pos(src,end)})
}
fn path(uri: &str) -> Option<PathBuf> {
    let mut iter = uri.strip_prefix("file://")?.bytes();
    let mut data = vec![];
    while let Some(c) = iter.next() {
        if c == b'%' {
            let a = (iter.next()? as char).to_digit(16)?;
            let b = (iter.next()? as char).to_digit(16)?;
            data.push((a * 16 + b) as u8)
        } else {
            data.push(c)
        }
    }
    let path = PathBuf::from(String::from_utf8(data).ok()?);
    path.is_absolute().then_some(path)
}
#[derive(Default)]
struct Server {
    docs: BTreeMap<String, String>,
    root: Option<PathBuf>,
    stopped: bool,
}
impl Server {
    fn diagnostics(&self, uri: &str, src: &str) -> Vec<Value> {
        let mut errors = vec![];
        let mut in_project = false;
        if let (Some(root), Some(file)) = (&self.root, path(uri)) {
            if file.starts_with(root.join("src")) && root.join("jaba.toml").is_file() {
                let result = jaba_project::Project::open(root).and_then(|project| {
                    let deps = project.packages(false)?;
                    let mut sources = jaba_project::Sources::default();
                    for (key, value) in &self.docs {
                        if let Some(p) = path(key) {
                            sources.overlays.insert(p, value.clone());
                        }
                    }
                    let outcome = project
                        .parse(&mut sources, &deps)
                        .and_then(|ast| jaba_check::check_all(&ast));
                    if let Some((base, _, _)) = sources
                        .files
                        .iter()
                        .find(|(_, name, _)| Path::new(name) == file)
                    {
                        in_project = true;
                        let range = *base..=base + src.len();
                        let ds = sources
                            .warnings
                            .into_iter()
                            .chain(outcome.err().unwrap_or_default());
                        for mut d in ds.filter(|d| range.contains(&d.p)) {
                            d.p -= base;
                            d.related = d.related.filter(|r| range.contains(r)).map(|r| r - base);
                            errors.push(d)
                        }
                    }
                    Ok(())
                });
                if let Err(e) = result {
                    in_project = true;
                    let msg = e.to_string();
                    let code = msg
                        .strip_prefix('J')
                        .and_then(|s| s.get(..4))
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(6000);
                    errors.push(err(0, code, msg))
                }
            }
        }
        if !in_project {
            let outcome = jaba_source::scan(src)
                .and_then(|(ts, w)| {
                    errors.extend(w);
                    jaba_syntax::parse(ts)
                })
                .and_then(|ast| jaba_check::check_all(&ast));
            if let Err(ds) = outcome {
                errors.extend(ds)
            }
        }
        errors.sort_by_key(|e| e.p);
        errors.into_iter().take(20).map(|d|{
            let machine:Value=serde_json::from_str(&d.render(uri,src,"machine")).unwrap_or_default();
            let end=machine["end"].as_u64().unwrap_or(d.p as u64) as usize;
            let msg=if d.hint.is_empty(){d.msg}else{format!("{}\n{}",d.msg,d.hint)};
            json!({"range":span(src,d.p,end),"severity":if d.warning{2}else{1},"code":machine["code"],"source":"jaba","message":msg,"data":machine["suggestions"]})
        }).collect()
    }
    fn definition(&self, uri: &str, p: usize) -> Option<Value> {
        let root = self.root.as_ref()?;
        let file = path(uri)?;
        if !file.starts_with(root.join("src")) {
            return None;
        }
        let project = jaba_project::Project::open(root).ok()?;
        let deps = project.packages(false).ok()?;
        let mut sources = jaba_project::Sources::default();
        sources.overlays = self
            .docs
            .iter()
            .filter_map(|(key, value)| Some((path(key)?, value.clone())))
            .collect();
        project.parse(&mut sources, &deps).ok()?;
        let (name, text, at) = sources.definition(&file, p)?;
        let mut dest = String::from("file://");
        for x in name.bytes() {
            if x.is_ascii_alphanumeric() || b"/-_.~".contains(&x) {
                dest.push(x as char)
            } else {
                dest.push_str(&format!("%{x:02X}"))
            }
        }
        Some(json!({"uri":dest,"range":span(text,at,end_name(text,at))}))
    }
    fn features(&self, method: &str, params: &Value) -> Value {
        let Some(uri) = params["textDocument"]["uri"].as_str() else {
            return Value::Null;
        };
        let Some(src) = self.docs.get(uri) else {
            return Value::Null;
        };
        let tokens = jaba_source::scan(src).map(|v| v.0).unwrap_or_default();
        if method == "textDocument/formatting" {
            return match tooling::formatted(src, &tokens) {
                Ok(text) if text != *src => json!([{"range":span(src,0,src.len()),"newText":text}]),
                _ => json!([]),
            };
        }
        let Some(p) = offset(src, &params["position"]) else {
            return Value::Null;
        };
        if method == "textDocument/completion" {
            let mut items:Vec<_>=jaba_input::vocabulary().map(|(key,word)|json!({"label":word,"detail":key,"filterText":format!("{key} {word}"),"insertText":word,"kind":14})).collect();
            for t in declarations(&tokens).filter(|t| t.p < p).take(512) {
                items.push(json!({"label":t.s,"kind":6}))
            }
            return json!(items);
        }
        let Some(word) = tokens
            .iter()
            .find(|t| ident(&t.s) && t.p <= p && p <= end_name(src, t.p))
        else {
            return Value::Null;
        };
        if let Some(target) = self.definition(uri, word.p) {
            return target;
        }
        let mut choices = declarations(&tokens).filter(|t| t.s == word.s);
        if let Some(first) = choices.next() {
            let t = choices.filter(|t| t.p <= p).last().unwrap_or(first);
            return json!({"uri":uri,"range":span(src,t.p,end_name(src,t.p))});
        }
        Value::Null
    }
}
fn end_name(src: &str, at: usize) -> usize {
    let mut end = at;
    for c in src[at..].chars() {
        if !unicode_ident::is_xid_continue(c) {
            break;
        }
        end += c.len_utf8()
    }
    end
}
fn declarations(tokens: &[Token]) -> impl Iterator<Item = &Token> {
    tokens.iter().enumerate().filter_map(|(i, t)| {
        if ident(&t.s)
            && (i > 0
                && matches!(
                    tokens[i - 1].s.as_str(),
                    "کار_وکړه" | "جوړ_کړه" | "انتخاب" | "خاصيت" | "په_نوم"
                )
                || tokens
                    .get(i + 1)
                    .is_some_and(|t| matches!(t.s.as_str(), "=" | "برابر" | ":")))
        {
            Some(t)
        } else {
            None
        }
    })
}
fn send(value: Value) -> io::Result<()> {
    let msg = value.to_string();
    let mut out = io::stdout().lock();
    write!(out, "Content-Length: {}\r\n\r\n{msg}", msg.len())?;
    out.flush()
}
fn read(input: &mut impl BufRead) -> io::Result<Option<Value>> {
    let bad = || io::Error::other("J6200 LSP");
    let mut length = None;
    for _ in 0..32 {
        let mut line = String::new();
        if input.take(8193).read_line(&mut line)? == 0 {
            return Ok(None);
        }
        if line.len() > 8192 {
            return Err(bad());
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            if key.eq_ignore_ascii_case("Content-Length") {
                length = value.trim().parse::<usize>().ok()
            }
        }
    }
    let n = length.filter(|n| *n <= 16 * 1024 * 1024).ok_or_else(bad)?;
    let mut body = vec![0; n];
    input.read_exact(&mut body)?;
    serde_json::from_slice(&body)
        .map(Some)
        .map_err(io::Error::other)
}
fn publish(uri: &str, ds: Vec<Value>) -> io::Result<()> {
    send(
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":ds}}),
    )
}
pub fn run() -> io::Result<i32> {
    let mut server = Server::default();
    let mut input = io::stdin().lock();
    while let Some(req) = read(&mut input)? {
        let id = &req["id"];
        let params = &req["params"];
        let method = req["method"].as_str().unwrap_or("");
        let td = &params["textDocument"];
        let uri = td["uri"].as_str().unwrap_or("");
        let result = match method {
            "initialize" => {
                server.root = params["rootUri"]
                    .as_str()
                    .and_then(path)
                    .and_then(|p| p.canonicalize().ok());
                json!({"capabilities":{"positionEncoding":"utf-16","textDocumentSync":1,"completionProvider":{},"definitionProvider":true,"documentFormattingProvider":true},"serverInfo":{"name":"Jaba","version":env!("CARGO_PKG_VERSION")}})
            }
            "exit" => return Ok(i32::from(!server.stopped)),
            "shutdown" => {
                server.stopped = true;
                Value::Null
            }
            "textDocument/didClose" | "textDocument/didOpen" | "textDocument/didChange" => {
                if method.ends_with("Close") {
                    server.docs.remove(uri);
                    publish(uri, vec![])?;
                } else {
                    let data = if method.ends_with("Open") {
                        &td["text"]
                    } else {
                        &params["contentChanges"][0]["text"]
                    };
                    if let Some(text) = data.as_str() {
                        if text.len() > 4194304
                            || (server.docs.len() >= 64 && !server.docs.contains_key(uri))
                        {
                            return Err(io::Error::other("J6201 LSP"));
                        }
                        server.docs.insert(uri.to_owned(), text.to_owned());
                    }
                }
                for (u, src) in &server.docs {
                    publish(u, server.diagnostics(u, src))?
                }
                continue;
            }
            "textDocument/definition" | "textDocument/completion" | "textDocument/formatting" => {
                server.features(method, params)
            }
            _ => {
                if !id.is_null() {
                    send(
                        json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
                    )?
                }
                continue;
            }
        };
        if !id.is_null() {
            send(json!({"jsonrpc":"2.0","id":id,"result":result}))?
        }
    }
    Ok(0)
}
