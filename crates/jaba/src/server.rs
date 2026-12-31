//! LSP over stdin/stdout. Positions on the wire default to UTF-16 code units.
//! Edits live in memory. Analysis uses the same front end as "wagora".
use super::*;
use jaba_source::{Token, ident};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{BufRead, Write},
    path::Path,
};

mod assistance;
// Each khidmatgar process serves exactly one stdio connection. Freeze the
// negotiated units for all message handlers, including semantic token deltas.
#[derive(Clone, Copy)]
enum Encoding {
    Utf8,
    Utf16,
    Utf32,
}
static ENCODING: std::sync::OnceLock<Encoding> = std::sync::OnceLock::new();
impl Encoding {
    fn negotiate(preferences: &Value) -> Self {
        preferences
            .as_array()
            .into_iter()
            .flatten()
            .find_map(|v| match v.as_str()? {
                "utf-8" => Some(Self::Utf8),
                "utf-16" => Some(Self::Utf16),
                "utf-32" => Some(Self::Utf32),
                _ => None,
            })
            .unwrap_or(Self::Utf16)
    }
    fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Utf16 => "utf-16",
            Self::Utf32 => "utf-32",
        }
    }
    fn count(self, s: &str) -> usize {
        match self {
            Self::Utf8 => s.len(),
            Self::Utf16 => s.encode_utf16().count(),
            Self::Utf32 => s.chars().count(),
        }
    }
}
fn encoding() -> Encoding {
    ENCODING.get().copied().unwrap_or(Encoding::Utf16)
}

fn pos(src: &str, p: usize) -> Value {
    let prefix = &src[..p];
    let line = prefix.bytes().filter(|c| *c == b'\n').count();
    let ch = encoding().count(prefix.rsplit('\n').next().unwrap_or(""));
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
    let units_kind = encoding();
    let mut units = 0;
    for (i, c) in src[start..].char_indices() {
        if units == column {
            return Some(start + i);
        }
        if c == '\n' || units > column {
            return None;
        }
        units += match units_kind {
            Encoding::Utf8 => c.len_utf8(),
            Encoding::Utf16 => c.len_utf16(),
            Encoding::Utf32 => 1,
        }
    }
    (units == column).then_some(src.len())
}
fn span(src: &str, start: usize, end: usize) -> Value {
    json!({"start":pos(src,start),"end":pos(src,end)})
}
fn path(uri: &str) -> Option<PathBuf> {
    let url = url::Url::parse(uri).ok()?;
    if url.scheme() != "file" || url.host().is_some() {
        return None;
    }
    let file = url.to_file_path().ok()?;
    if !file.is_absolute() {
        return None;
    }
    // Match the canonical project root, including Windows verbatim prefixes.
    Some(file.canonicalize().unwrap_or(file))
}
#[derive(Default)]
struct Server {
    docs: BTreeMap<String, String>,
    cache: std::cell::RefCell<jaba_project::ModuleCache>,
    root: Option<PathBuf>,
    roots: Vec<PathBuf>,
    versions: BTreeMap<String, i64>,
    related: bool,
    completion_lists: bool,
    stopped: bool,
}
// One compiler pass per affected root and notification. Keep snapshots local
// to a publication batch so quick fixes and disk changes never reuse stale data.
struct Analysis {
    files: BTreeMap<PathBuf, usize>,
    sources: Vec<(usize, String, String)>,
    errors: Vec<Error>,
}
type ProjectReport = Result<Analysis, Error>;
impl Server {
    fn analyze_root(&self, root: &Path, overlay: Option<(&Path, &str)>) -> ProjectReport {
        jaba_project::Project::open(root)
            .and_then(|project| {
                let deps = project.packages(false)?;
                let mut sources = jaba_project::Sources::default();
                for (key, value) in &self.docs {
                    if let Some(p) = path(key).filter(|p| p.starts_with(root)) {
                        sources.overlays.insert(p, value.clone());
                    }
                }
                if let Some((file, text)) = overlay {
                    sources.overlays.insert(file.into(), text.to_owned());
                } else {
                    sources.cache = Some(self.cache.take());
                }
                let outcome = project
                    .parse(&mut sources, &deps)
                    .and_then(|ast| jaba_check::check_all(&ast));
                if let Some(cache) = sources.cache.take() {
                    self.cache.replace(cache);
                }
                let files = sources
                    .files
                    .iter()
                    .map(|(base, name, _)| (PathBuf::from(name), *base))
                    .collect();
                let mut errors = sources.warnings;
                errors.extend(outcome.err().unwrap_or_default());
                Ok(Analysis {
                    files,
                    sources: sources.files,
                    errors,
                })
            })
            .map_err(|e| {
                let msg = e.to_string();
                let code = msg
                    .strip_prefix('J')
                    .and_then(|s| s.get(..4))
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(6000);
                err(0, code, msg)
            })
    }
    fn diagnostics(&self, uri: &str, src: &str) -> Vec<Value> {
        let report = self
            .project_root(uri)
            .zip(path(uri))
            .filter(|(r, p)| p.starts_with(r.join("src")))
            .map(|(root, file)| self.analyze_root(&root, Some((&file, src))));
        self.report(uri, src, report.as_ref())
    }
    fn report(&self, uri: &str, src: &str, report: Option<&ProjectReport>) -> Vec<Value> {
        let mut errors = vec![];
        let mut in_project = false;
        let mut snapshot = None;
        match report {
            Some(Err(e)) => {
                in_project = true;
                errors.push(e.clone())
            }
            Some(Ok(check)) => {
                if let Some(&base) = path(uri).and_then(|p| check.files.get(&p)) {
                    in_project = true;
                    snapshot = Some((check, base));
                    let range = base..=base + src.len();
                    for mut d in check
                        .errors
                        .iter()
                        .filter(|d| range.contains(&d.p))
                        .cloned()
                    {
                        d.p -= base;
                        d.later_use = d.later_use.filter(|r| range.contains(r)).map(|r| r - base);
                        errors.push(d);
                    }
                }
            }
            None => (),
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
        errors
            .into_iter()
            .take(20)
            .map(|d| {
                let end = jaba_source::token_end(src, d.p);
                let mut msg = d.msg;
                let mut suggestions = Vec::new();
                if !d.hint.is_empty() {
                    msg.push('\n');
                    msg.push_str(&d.hint);
                    suggestions.push(d.hint);
                }
                let mut reported = json!({
                    "range": span(src, d.p, end),
                    "severity": if d.warning { 2 } else { 1 },
                    "code": format!("J{:04}", d.code),
                    "source": "jaba",
                    "message": msg,
                    "data": suggestions,
                });
                if self.related
                    && let Some(at) = d.related
                    && let Some(location) = related_location(uri, src, snapshot, at)
                {
                    let message = match d.code {
                        3001 => "انتقال · Ownership moved here",
                        3002 => "قرض · Borrowed value originates here",
                        3006 => "حواله · Borrow starts here",
                        _ => "اړوند ځای · Related binding or earlier use",
                    };
                    let mut links = vec![json!({"location": location, "message": message})];
                    if let Some(last) = d.later_use.filter(|at| src.is_char_boundary(*at)) {
                        links.push(json!({
                            "location": {"uri": uri, "range": span(src, last, end_name(src, last))},
                            "message": "حواله · This use keeps the borrow active",
                        }));
                    }
                    reported["relatedInformation"] = json!(links);
                }
                reported
            })
            .collect()
    }
    fn definition(&self, uri: &str, p: usize) -> Option<Value> {
        let root = self.project_root(uri)?;
        let file = path(uri)?;
        if !file.starts_with(root.join("src")) {
            return None;
        }
        let project = jaba_project::Project::open(&root).ok()?;
        let deps = project.packages(false).ok()?;
        let mut sources = jaba_project::Sources::default();
        sources.overlays = self
            .docs
            .iter()
            .filter_map(|(key, value)| Some((path(key)?, value.clone())))
            .collect();
        project.parse(&mut sources, &deps).ok()?;
        let (name, text, at) = sources.definition(&file, p)?;
        let dest = url::Url::from_file_path(name).ok()?;
        let dest = dest.as_str();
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
        if method == "textDocument/formatting" || method == "textDocument/rangeFormatting" {
            if tokens.is_empty() {
                return json!([]);
            }
            if method.ends_with("rangeFormatting") {
                return assistance::format_range(src, &tokens, &params["range"]);
            }
            return match tooling::formatted(src, &tokens) {
                Ok(text) if text != *src => json!([{"range":span(src,0,src.len()),"newText":text}]),
                _ => json!([]),
            };
        }
        if method == "textDocument/inlayHint" {
            return assistance::hints(src, &tokens, &params["range"]);
        }
        if method == "textDocument/documentSymbol" {
            return json!(assistance::symbols(src, &tokens, uri, ""));
        }
        if method == "textDocument/codeAction" {
            return self.fixes(uri, src, params);
        }
        if method == "textDocument/semanticTokens/full" {
            return assistance::semantic(src, &tokens);
        }
        let Some(p) = offset(src, &params["position"]) else {
            return Value::Null;
        };
        if method == "textDocument/completion" {
            let Some(prefix) = assistance::prefix(src, p) else {
                return json!([]);
            };
            return assistance::completions(src, &tokens, p, &prefix, self.completion_lists);
        }
        if method == "textDocument/signatureHelp" {
            return assistance::signature(src, p, &tokens);
        }
        let Some(word) = tokens
            .iter()
            .find(|t| ident(&t.s) && t.p <= p && p <= end_name(src, t.p))
        else {
            return Value::Null;
        };
        if let Some(answer) = self.linked(method, params, uri, word) {
            return answer;
        }
        if let Some(answer) = self.local(method, params, uri, src, &tokens, word) {
            return answer;
        }
        if method == "textDocument/hover" {
            if let Some(info) = assistance::function_hover(src, &tokens, word) {
                return info;
            }
            return json!({"contents":assistance::help(&word.s)});
        }
        if method != "textDocument/definition" {
            return Value::Null;
        }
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
// Resolve the related position in the same compiler snapshot as the
// error. A parameter declaration may be in an unsaved imported file.
fn related_location(
    uri: &str,
    src: &str,
    snapshot: Option<(&Analysis, usize)>,
    at: usize,
) -> Option<Value> {
    let location = |uri: &str, text: &str, p: usize| {
        text.is_char_boundary(p)
            .then(|| json!({"uri":uri,"range":span(text,p,jaba_source::token_end(text,p))}))
    };
    let Some((check, base)) = snapshot else {
        return location(uri, src, at);
    };
    if (base..=base + src.len()).contains(&at) {
        return location(uri, src, at - base);
    }
    let i = check
        .sources
        .partition_point(|(offset, _, _)| *offset <= at)
        .checked_sub(1)?;
    let (offset, path, text) = &check.sources[i];
    let url = url::Url::from_file_path(path).ok()?;
    location(url.as_str(), text, at - offset)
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
fn changed(old: Option<&String>, changes: &Value) -> Option<String> {
    let mut text = old.cloned();
    for change in changes.as_array()? {
        let new = change["text"].as_str()?;
        if let Some(r) = change.get("range") {
            let text = text.as_mut()?;
            let a = offset(text, &r["start"])?;
            let b = offset(text, &r["end"])?;
            if b < a {
                return None;
            }
            text.replace_range(a..b, new);
        } else {
            text = Some(new.into())
        }
        if text.as_ref()?.len() > 4194304 {
            return None;
        }
    }
    text
}
fn publish(uri: &str, version: Option<&i64>, ds: Vec<Value>) -> io::Result<()> {
    send(
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":version,"diagnostics":ds}}),
    )
}
pub fn run() -> io::Result<i32> {
    let mut server = Server::default();
    // Keep input responsive to cancellation during type checking. Limit
    // read-ahead and release pending ids as soon as the reply is decided.
    use std::sync::{Arc, Mutex, mpsc};
    let pending = Arc::new(Mutex::new(BTreeMap::<String, bool>::new()));
    let registry = pending.clone();
    let (tx, rx) = mpsc::sync_channel(4);
    std::thread::spawn(move || {
        let mut input = io::stdin().lock();
        loop {
            let req = match read(&mut input) {
                Ok(Some(req)) => req,
                Ok(None) => break,
                Err(e) => {
                    let _ = tx.send(Err(e));
                    break;
                }
            };
            if req["method"] == "$/cancelRequest" {
                if let Some(flag) = registry
                    .lock()
                    .unwrap()
                    .get_mut(&req["params"]["id"].to_string())
                {
                    *flag = true
                }
                continue;
            }
            if !req["id"].is_null() {
                registry
                    .lock()
                    .unwrap()
                    .insert(req["id"].to_string(), false);
            }
            let exit = req["method"] == "exit";
            if tx.send(Ok(req)).is_err() || exit {
                break;
            }
        }
    });
    for incoming in rx {
        let req = incoming?;
        let id = &req["id"];
        let params = &req["params"];
        let method = req["method"].as_str().unwrap_or("");
        let td = &params["textDocument"];
        let uri = td["uri"].as_str().unwrap_or("");
        let key = id.to_string();
        let canceled = || {
            send(
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32800,"message":"Request cancelled"}}),
            )
        };
        if pending.lock().unwrap().get(&key) == Some(&true) {
            pending.lock().unwrap().remove(&key);
            canceled()?;
            continue;
        }
        let result = match method {
            "initialize" => {
                ENCODING.get_or_init(|| {
                    Encoding::negotiate(&params["capabilities"]["general"]["positionEncodings"])
                });
                server.completion_lists =
                    params["capabilities"]["textDocument"]["completion"].is_object();
                server.related = params["capabilities"]["textDocument"]["publishDiagnostics"]["relatedInformation"]
                    == true;
                server.roots = params["workspaceFolders"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|f| path(f["uri"].as_str()?))
                    .collect();
                server.root = params["rootUri"]
                    .as_str()
                    .and_then(path)
                    .and_then(|p| p.canonicalize().ok());
                json!({"capabilities":{"positionEncoding":encoding().name(),"textDocumentSync":if params["capabilities"]["textDocument"]["synchronization"].is_object(){2}else{1},"completionProvider":{"triggerCharacters":["."]},"referencesProvider":true,"hoverProvider":true,"inlayHintProvider":true,"renameProvider":true,"codeActionProvider":true,"documentRangeFormattingProvider":true,"documentSymbolProvider":true,"workspaceSymbolProvider":true,"signatureHelpProvider":{"triggerCharacters":["(",",","،"]},"semanticTokensProvider":{"legend":{"tokenTypes":["variable","function","type"],"tokenModifiers":[]},"full":true},"definitionProvider":true,"documentFormattingProvider":true},"serverInfo":{"name":"Jaba","version":env!("CARGO_PKG_VERSION")}})
            }
            "exit" => return Ok(i32::from(!server.stopped)),
            "shutdown" => {
                server.stopped = true;
                Value::Null
            }
            "textDocument/didClose" | "textDocument/didOpen" | "textDocument/didChange" => {
                if method.ends_with("Close") {
                    server.docs.remove(uri);
                    if server.docs.is_empty() {
                        server.cache.take();
                    }
                    server.versions.remove(uri);
                    publish(uri, None, vec![])?;
                } else {
                    let version = td["version"].as_i64();
                    if method.ends_with("Change")
                        && version
                            .is_some_and(|v| server.versions.get(uri).is_some_and(|old| *old >= v))
                    {
                        continue;
                    }
                    let data = if method.ends_with("Open") {
                        td["text"].as_str().map(str::to_owned)
                    } else {
                        changed(server.docs.get(uri), &params["contentChanges"])
                    };
                    if let Some(text) = data.filter(|text| {
                        text.len() <= 4194304
                            && (server.docs.len() < 64 || server.docs.contains_key(uri))
                    }) {
                        if let Some(v) = version {
                            server.versions.insert(uri.into(), v);
                        }
                        server.docs.insert(uri.to_owned(), text);
                    } else {
                        // Never apply a subsequent range edit to a stale or missing buffer.
                        server.docs.remove(uri);
                        server.versions.remove(uri);
                        publish(
                            uri,
                            version.as_ref(),
                            vec![
                                json!({"code":"J6201","source":"Jaba","severity":1,"range":span("",0,0),"message":"J6201 · Check document synchronization, the 4 MiB file limit and the 64 open file limit. Close and reopen the file."}),
                            ],
                        )?;
                        continue;
                    }
                }
                let root = server.project_root(uri);
                let mut report = None;
                for (u, src) in &server.docs {
                    if u != uri && (root.is_none() || root != server.project_root(u)) {
                        continue;
                    }
                    let batch = root
                        .as_ref()
                        .filter(|r| path(u).is_some_and(|p| p.starts_with(r.join("src"))))
                        .map(|r| &*report.get_or_insert_with(|| server.analyze_root(r, None)));
                    publish(u, server.versions.get(u), server.report(u, src, batch))?
                }
                continue;
            }
            "workspace/symbol" => server.search(params["query"].as_str().unwrap_or_default()),
            "textDocument/inlayHint"
            | "textDocument/semanticTokens/full"
            | "textDocument/hover"
            | "textDocument/documentSymbol"
            | "textDocument/signatureHelp"
            | "textDocument/references"
            | "textDocument/rename"
            | "textDocument/codeAction"
            | "textDocument/rangeFormatting"
            | "textDocument/definition"
            | "textDocument/completion"
            | "textDocument/formatting" => server.features(method, params),
            _ => {
                if !id.is_null() {
                    pending.lock().unwrap().remove(&key);
                    send(
                        json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
                    )?
                }
                continue;
            }
        };
        if !id.is_null() {
            if pending.lock().unwrap().remove(&key) == Some(true) {
                canceled()?;
            } else {
                send(json!({"jsonrpc":"2.0","id":id,"result":result}))?
            }
        }
    }
    Ok(0)
}
