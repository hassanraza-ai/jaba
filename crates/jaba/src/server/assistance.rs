//! Read-only assistance. Edits are returned to the client with document versions.
use super::*;
pub(super) fn prefix(src: &str, p: usize) -> Option<String> {
    let line = src[..p].rsplit('\n').next()?;
    let mut quote = None;
    let mut escape = false;
    for c in line.chars() {
        if escape {
            escape = false;
            continue;
        }
        if let Some(q) = quote {
            if c == '\\' {
                escape = true
            } else if c == q {
                quote = None
            }
        } else if c == '#' {
            return None;
        } else if matches!(c, '"' | '\'') {
            quote = Some(c)
        }
    }
    quote.is_none().then(|| {
        line.rsplit(|c| !unicode_ident::is_xid_continue(c))
            .next()
            .unwrap_or("")
            .to_lowercase()
    })
}
// Ask the checker which record owns the incomplete field. A diagnostic
// elsewhere in the file must never nominate an unrelated declaration.
fn record_fields(src: &str, p: usize, key: &str) -> Option<Vec<Value>> {
    if src.len() > 65536 {
        return None;
    }
    let start = src[..p]
        .trim_end_matches(unicode_ident::is_xid_continue)
        .len();
    if !src[..start].ends_with('.') {
        return None;
    }
    let mut probe = src.to_owned();
    probe.replace_range(start..end_name(src, p), "jabaFieldProbeD95");
    let ast = jaba_syntax::parse(jaba_source::scan(&probe).ok()?.0).ok()?;
    let errors = jaba_check::check_all(&ast).err()?;
    let owner = errors
        .iter()
        .find(|d| d.code == 2024 && d.p == start)?
        .related?;
    let record = ast.defs.iter().find(|d| d.p == owner)?;
    let jaba_syntax::Kind::Record(fields) = &record.kind else {
        return None;
    };
    let mut items = Vec::new();
    for field in fields {
        if field.public && field.name.to_lowercase().starts_with(key) {
            let detail = format!("{}.{} · {}", record.name, field.name, field.ty);
            items.push(json!({"label":field.name,"kind":5,"detail":detail}));
        }
    }
    Some(items)
}

pub(super) fn completions(src: &str, ts: &[Token], p: usize, typed: &str, lists: bool) -> Value {
    let key = jaba_source::canonical(typed);
    if let Some(items) = record_fields(src, p, &key) {
        return completion_result(items, lists);
    }
    let mut candidates = vec![];
    let mut scopes = vec![vec![]];
    let mut decls = declarations(ts).peekable();
    let indent = src[..p]
        .rsplit('\n')
        .next()
        .unwrap_or("")
        .bytes()
        .take_while(|b| *b == b' ')
        .count()
        / 4;
    for t in ts.iter().take_while(|t| t.p <= p) {
        match t.s.as_str() {
            "<in>" => scopes.push(vec![]),
            "<out>" if scopes.len() > 1 => {
                scopes.pop();
            }
            _ if decls.peek().is_some_and(|next| std::ptr::eq(*next, t)) => {
                decls.next();
                if t.p < p && t.s.to_lowercase().starts_with(&key) {
                    scopes.last_mut().unwrap().push(t.s.as_str());
                }
            }
            _ => (),
        }
    }
    scopes.truncate(indent + 1);
    for word in scopes
        .into_iter()
        .rev()
        .flat_map(|scope| scope.into_iter().rev())
        .take(512)
    {
        candidates.push((if word.to_lowercase() == key { 0 } else { 2 }, word, None));
    }
    for (hint, word) in jaba_input::vocabulary() {
        let rank = if hint == key || word == key {
            1
        } else if key.is_empty()
            && matches!(
                hint,
                "walika" | "ka" | "kar_oka" | "gani" | "jorka" | "wagora"
            )
        {
            2
        } else if hint.starts_with(&key) || word.starts_with(&key) {
            3
        } else {
            continue;
        };
        candidates.push((rank, word, Some(hint)));
    }
    candidates.sort_by_key(|c| c.0);
    let mut seen = std::collections::BTreeSet::new();
    let mut items = vec![];
    for (_, word, hint) in candidates {
        if !seen.insert(word) {
            continue;
        }
        let order = format!("{:04}", items.len());
        if let Some(hint) = hint {
            items.push(json!({"label":word,"detail":hint,"filterText":format!("{hint} {word}"),"insertText":word,"kind":14,"sortText":order,"documentation":help(word)}));
        } else {
            items.push(json!({"label":word,"kind":6,"sortText":order}));
        }
    }
    completion_result(items, lists)
}
fn completion_result(mut items: Vec<Value>, lists: bool) -> Value {
    if lists {
        let incomplete = items.len() > 16;
        items.truncate(16);
        json!({"isIncomplete":incomplete,"items":items})
    } else {
        json!(items)
    }
}
pub(super) fn help(word: &str) -> String {
    let hint = jaba_input::vocabulary()
        .find(|(_, w)| *w == word)
        .map_or("", |(k, _)| k);
    let gloss = jaba_input::gloss(word).unwrap_or("");
    let example = jaba_input::example(word).unwrap_or("");
    let mut lines = vec![format!("{word}  {hint}  {gloss}").trim().to_owned()];
    if !example.is_empty() {
        lines.push(example.to_string())
    }
    for e in jaba_catalog::ENTRIES.iter().filter(|e| e.name == word) {
        lines.push(format!("{}.{word}{:?} → {:?}", e.module, e.args, e.result));
    }
    lines.join("\n")
}
// Find a simple callee, skipping explicit type arguments. Qualified methods
// require module resolution and must not inherit a same-named local signature.
fn callee(ts: &[Token], open: usize) -> Option<usize> {
    let mut i = open.checked_sub(1)?;
    if ts[i].s == "]" {
        let mut depth = 1;
        while depth > 0 {
            i = i.checked_sub(1)?;
            match ts[i].s.as_str() {
                "]" => depth += 1,
                "[" => depth -= 1,
                _ => (),
            }
        }
        i = i.checked_sub(1)?;
    }
    (ident(&ts[i].s) && (i == 0 || !matches!(ts[i - 1].s.as_str(), "." | "کار_وکړه"))).then_some(i)
}

pub(super) fn signature(src: &str, p: usize, tokens: &[Token]) -> Value {
    if prefix(src, p).is_none() {
        return Value::Null;
    }
    let partial;
    let ts = if tokens.is_empty() {
        let Ok(t) = jaba_source::scan_incomplete(src) else {
            return Value::Null;
        };
        partial = t;
        &partial[..]
    } else {
        tokens
    };
    let mut stack = Vec::new();
    for (i, t) in ts.iter().enumerate().take_while(|(_, t)| t.p < p) {
        match t.s.as_str() {
            "(" | "[" => stack.push((i, 0usize)),
            ")" | "]" => {
                stack.pop();
            }
            "," => {
                if let Some((_, n)) = stack.last_mut() {
                    *n += 1;
                }
            }
            _ => (),
        }
    }
    let Some((name, active)) = stack.into_iter().rev().find_map(|(i, n)| {
        if ts[i].s != "(" {
            return None;
        }
        Some((&ts[callee(ts, i)?].s, n))
    }) else {
        return Value::Null;
    };
    let Some(i) = ts
        .windows(2)
        .position(|w| w[0].s == "کار_وکړه" && w[1].s == *name)
    else {
        return Value::Null;
    };
    let header = &ts[i..];
    let Some(end) = header.iter().position(|t| t.s == "<nl>") else {
        return Value::Null;
    };
    let header = &header[..=end];
    let Some(open) = header.iter().position(|t| t.s == "(") else {
        return Value::Null;
    };
    let mut params = Vec::new();
    let mut start = None;
    let mut depth = 0;
    for t in &header[open + 1..] {
        if depth == 0 && matches!(t.s.as_str(), "," | ")") {
            if let Some(a) = start.take() {
                params.push(json!({"label":src[a..t.p].trim()}));
            }
            if t.s == ")" {
                let label = src[header[0].p..header[end].p].trim_end();
                return json!({"signatures":[{"label":label,"parameters":params,"documentation":header[0].doc}],"activeSignature":0,"activeParameter":active.min(params.len().saturating_sub(1))});
            }
            continue;
        }
        start.get_or_insert(t.p);
        match t.s.as_str() {
            "(" | "[" => depth += 1,
            ")" | "]" => depth -= 1,
            _ => (),
        }
    }
    Value::Null
}
pub(super) fn function_hover(src: &str, ts: &[Token], word: &Token) -> Option<Value> {
    let ast = jaba_syntax::parse(ts.to_vec()).ok()?;
    let i = ts.iter().position(|t| t.p == word.p && t.s == word.s)?;
    for f in &ast.funcs {
        let start = ts.partition_point(|t| t.p < f.p);
        let end = ts[start..].iter().find(|t| t.s == "<nl>")?.p;
        if (f.p..end).contains(&word.p) {
            if let Some(g) = f.generics.iter().find(|g| {
                g.name == word.s
                    && (g.p == word.p
                        || (i > 0 && matches!(ts[i - 1].s.as_str(), ":" | "->" | "[" | ",")))
            }) {
                let bound = g
                    .bound
                    .as_deref()
                    .map(|b| format!(" · {b}"))
                    .unwrap_or_default();
                return Some(
                    json!({"contents":format!("{} · {} · Type parameter{bound}",g.name,f.name),"range":span(src,word.p,end_name(src,word.p))}),
                );
            }
        }
        if f.name == word.s
            && (f.p == word.p
                || (ts
                    .get(i + 1)
                    .is_some_and(|t| matches!(t.s.as_str(), "(" | "["))
                    && (i == 0 || ts[i - 1].s != ".")))
        {
            let label = format!("کار_وکړه {}", &src[f.p..end]);
            let docs = f.doc.chars().take(1024).collect::<String>();
            return Some(
                json!({"contents":format!("{label}\n{docs}").trim(),"range":span(src,word.p,end_name(src,word.p))}),
            );
        }
    }
    None
}
pub(super) fn symbols(src: &str, ts: &[Token], uri: &str, q: &str) -> Vec<Value> {
    declarations(ts).filter(|t|t.s.contains(q)).take(512).map(|t|{
 let kind=if src[..t.p].ends_with("کار_وکړه "){12}else{13};
 json!({"name":t.s,"kind":kind,"location":{"uri":uri,"range":span(src,t.p,end_name(src,t.p))}})
 }).collect()
}
pub(super) fn semantic(src: &str, ts: &[Token]) -> Value {
    let mut data = vec![];
    let mut last = 0;
    for t in declarations(ts).take(10000) {
        let gap = &src[last..t.p];
        let lines = gap.matches('\n').count();
        let delta = encoding().count(gap.rsplit('\n').next().unwrap());

        let kind = if gap.ends_with("کار_وکړه ") {
            1
        } else if gap.ends_with("جوړ_کړه ") {
            2
        } else {
            0
        };
        data.extend([
            lines,
            delta,
            encoding().count(&src[t.p..end_name(src, t.p)]),
            kind,
            0,
        ]);
        last = t.p;
    }

    json!({"data":data})
}
pub(super) fn format_range(src: &str, ts: &[Token], r: &Value) -> Value {
    let (Some(a), Some(b)) = (offset(src, &r["start"]), offset(src, &r["end"])) else {
        return json!([]);
    };
    if b < a {
        return json!([]);
    }
    let Ok(text) = tooling::formatted(src, ts) else {
        return json!([]);
    };
    if text.lines().count() != src.lines().count() {
        return json!([]);
    }
    let mut at = 0;
    let mut edits = vec![];
    for (line, new) in src.split_inclusive('\n').zip(text.lines()) {
        let old = line.trim_end_matches(['\r', '\n']);
        if at >= a && at + old.len() <= b && new != old {
            edits.push(json!({"range":span(src,at,at+old.len()),"newText":new}))
        }
        at += line.len();
    }
    json!(edits)
}
struct Member {
    declaration: usize,
    sites: Vec<usize>,
    label: String,
    field: bool,
}

// Generic parameters are scoped by the parser, fields by the receiver type.
// A generic body can have multiple specializations at the same byte position.
fn member(
    ast: &jaba_syntax::Program,
    index: &jaba_check::EditorIndex,
    at: usize,
    name: &str,
) -> Option<Member> {
    let owners = ast
        .funcs
        .iter()
        .map(|f| (&f.name, &f.generics))
        .chain(ast.defs.iter().map(|d| (&d.name, &d.generics)));
    for (owner, params) in owners {
        for g in params {
            if g.name == name && (g.p == at || g.uses.contains(&at)) {
                return Some(Member {
                    declaration: g.p,
                    sites: std::iter::once(g.p).chain(g.uses.iter().copied()).collect(),
                    label: format!(
                        "{} · {} · Type parameter{}",
                        g.name,
                        owner,
                        g.bound
                            .as_ref()
                            .map(|b| format!(" · {b}"))
                            .unwrap_or_default()
                    ),
                    field: false,
                });
            }
        }
    }
    let mut found = None;
    for d in &ast.defs {
        let jaba_syntax::Kind::Record(fields) = &d.kind else {
            continue;
        };
        for field in fields.iter().filter(|f| f.name == name) {
            let uses = index.fields.get(&field.name_at);
            if field.name_at != at && !uses.is_some_and(|s| s.contains(&at)) {
                continue;
            }
            if found.is_some() {
                return None;
            }
            found = Some(Member {
                declaration: field.name_at,
                sites: std::iter::once(field.name_at)
                    .chain(uses.into_iter().flatten().copied())
                    .collect(),
                label: format!("{}.{} · {}", d.name, field.name, field.ty),
                field: true,
            });
        }
    }
    found
}
impl Server {
    pub(super) fn project_root(&self, uri: &str) -> Option<PathBuf> {
        let file = path(uri)?;
        let root = self
            .roots
            .iter()
            .chain(self.root.iter())
            .filter(|r| file.starts_with(r))
            .max_by_key(|r| r.components().count())?;
        file.parent()?
            .ancestors()
            .take_while(|dir| dir.starts_with(root))
            .find(|dir| {
                dir.join("jaba.toml")
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file())
            })
            .map(Path::to_owned)
    }
    pub(super) fn search(&self, q: &str) -> Value {
        let mut hits = vec![];
        for (uri, src) in &self.docs {
            if let Ok((ts, _)) = jaba_source::scan(src) {
                hits.extend(symbols(src, &ts, uri, q))
            }
            if hits.len() >= 512 {
                break;
            }
        }
        // Query only files resolved by the compiler. Avoid crawling the workspace.
        let mut seen = std::collections::BTreeSet::new();
        let opened: std::collections::BTreeSet<_> =
            self.docs.keys().filter_map(|u| path(u)).collect();
        for uri in self.docs.keys() {
            let Some(root) = self.project_root(uri) else {
                continue;
            };
            if hits.len() >= 512 || !seen.insert(root.clone()) {
                continue;
            }
            let Ok(project) = jaba_project::Project::open(&root) else {
                continue;
            };
            let Ok(deps) = project.packages(false) else {
                continue;
            };
            let mut sources = jaba_project::Sources::default();
            for (key, value) in &self.docs {
                if let Some(p) = path(key) {
                    sources.overlays.insert(p, value.clone());
                }
            }
            let _ = project.parse(&mut sources, &deps);
            for (_, filename, text) in sources.files {
                let file = Path::new(&filename);
                if opened.contains(file) || !file.starts_with(root.join("src")) {
                    continue;
                }
                if let Ok(url) = url::Url::from_file_path(file)
                    && let Ok((ts, _)) = jaba_source::scan(&text)
                {
                    hits.extend(symbols(&text, &ts, url.as_str(), q))
                }
                if hits.len() >= 512 {
                    break;
                }
            }
        }
        hits.truncate(512);
        json!(hits)
    }
    fn edit(&self, uri: &str, edits: Vec<Value>) -> Value {
        json!({"documentChanges":[{"textDocument":{"uri":uri,"version":self.versions.get(uri)},"edits":edits}]})
    }
    pub(super) fn fixes(&self, uri: &str, src: &str, params: &Value) -> Value {
        let mut actions = vec![];
        for d in self.diagnostics(uri, src) {
            if d["code"] != "J1001"
                || d["range"]["start"]["line"] != params["range"]["start"]["line"]
            {
                continue;
            }
            let Some(word) = d["data"][0]
                .as_str()
                .and_then(|s| s.split_once('«'))
                .and_then(|(_, s)| s.split_once('»'))
                .map(|(s, _)| s)
            else {
                continue;
            };
            let r = &d["range"];
            if let (Some(a), Some(b)) = (offset(src, &r["start"]), offset(src, &r["end"])) {
                let mut candidate = src.to_owned();
                candidate.replace_range(a..b, word);
                if !ident(word) || !self.diagnostics(uri, &candidate).is_empty() {
                    continue;
                }
                let edit = self.edit(uri, vec![json!({"range":r,"newText":word})]);
                actions.push(json!({"title":format!("سم کړه · {word}"),"kind":"quickfix","diagnostics":[d],"edit":edit}));
            }
        }
        json!(actions)
    }
    fn document_uri(&self, file: &str, fallback: &str) -> Option<String> {
        if file.is_empty() {
            return Some(fallback.to_owned());
        }
        let dest = Path::new(file);
        if let Some(key) = self.docs.keys().find(|k| path(k).as_deref() == Some(dest)) {
            return Some(key.clone());
        }
        Some(url::Url::from_file_path(dest).ok()?.to_string())
    }
    pub(super) fn local(
        &self,
        method: &str,
        params: &Value,
        uri: &str,
        src: &str,
        ts: &[Token],
        word: &Token,
    ) -> Option<Value> {
        // Imported sources share one compiler offset space. Convert only
        // sites from this buffer and check the complete graph after edits.
        let project = self
            .project_root(uri)
            .filter(|r| path(uri).is_some_and(|p| p.starts_with(r.join("src"))));
        let analyze = |mut overlays: BTreeMap<PathBuf,String>| -> Option<(jaba_syntax::Program, usize,jaba_project::Sources)> {
            if let Some(root) = &project {
                let project = jaba_project::Project::open(root).ok()?;
                let deps = project.packages(false).ok()?;
                let file = path(uri)?;
                let mut sources = jaba_project::Sources::default();
                for (key, value) in &self.docs {
                    if let Some(p) = path(key) {
                        sources.overlays.insert(p, value.clone());
                    }
                }
                sources.overlays.append(&mut overlays);
                let ast = project.parse(&mut sources, &deps).ok()?;
                let base = sources
                    .files
                    .iter()
                    .find(|(_, name, _)| Path::new(name) == file)?
                    .0;
                Some((ast, base,sources))
            } else {
                let text=overlays.remove(Path::new("")).unwrap_or_else(||src.into());
                let tokens = if text == src {
                    ts.to_vec()
                } else {
                    jaba_source::scan(&text).ok()?.0
                };
                let mut sources=jaba_project::Sources::default();
                sources.files.push((0,String::new(),text));
                Some((jaba_syntax::parse(tokens).ok()?, 0,sources))
            }
        };
        let (ast, base, sources) = analyze(BTreeMap::new())?;
        let (ir, index) = jaba_check::check_index(&ast).ok()?;
        if let Some(group) = member(&ast, &index, base + word.p, &word.s) {
            let mut locations = vec![];
            let mut files = BTreeMap::<usize, Vec<usize>>::new();
            for &at in &group.sites {
                let i = sources
                    .files
                    .partition_point(|(start, _, _)| *start <= at)
                    .checked_sub(1)?;
                let (start, file, text) = &sources.files[i];
                let p = at - start;
                if !text.is_char_boundary(p)
                    || jaba_source::canonical(&text[p..end_name(text, p)]) != word.s
                {
                    return Some(Value::Null);
                }
                let key = self.document_uri(file, uri)?;
                let loc = json!({"uri":key,"range":span(text,p,end_name(text,p))});
                if at == group.declaration && method == "textDocument/definition" {
                    return Some(loc);
                }
                if at != group.declaration || params["context"]["includeDeclaration"] == true {
                    locations.push(loc)
                }
                files.entry(i).or_default().push(p);
            }
            match method {
                "textDocument/hover" => {
                    return Some(
                        json!({"contents":group.label,"range":span(src,word.p,end_name(src,word.p))}),
                    );
                }
                "textDocument/references" => return Some(json!(locations)),
                "textDocument/rename" => (),
                _ => return Some(Value::Null),
            }
            let new = params["newName"].as_str()?;
            let canonical = jaba_source::canonical(new);
            if !ident(new) || group.sites.len()>2048 || jaba_input::vocabulary().any(|(_,w)|w==canonical)
                // An uninstantiated generic body may have additional reads.
                || (group.field && ast.funcs.iter().any(|f|!f.generics.is_empty()))
            {
                return Some(Value::Null);
            }
            let mut overlays = BTreeMap::new();
            let mut expected = vec![];
            let mut changes = vec![];
            let mut declaration = None;
            for (i, mut sites) in files {
                let (start, file, text) = &sources.files[i];
                let key = self.document_uri(file, uri)?;
                if let Some(root) = &project
                    && !Path::new(file)
                        .canonicalize()
                        .ok()?
                        .starts_with(root.join("src"))
                {
                    return Some(Value::Null);
                }
                if jaba_source::scan(text)
                    .ok()?
                    .0
                    .iter()
                    .any(|t| t.s == canonical)
                {
                    return Some(Value::Null);
                }
                sites.sort_unstable();
                sites.dedup();
                let mut candidate = String::new();
                let mut old = 0;
                let mut edits = vec![];
                for p in sites {
                    candidate.push_str(&text[old..p]);
                    expected.push((i, candidate.len()));
                    if start + p == group.declaration {
                        declaration = Some((i, candidate.len()))
                    }
                    candidate.push_str(new);
                    old = end_name(text, p);
                    edits.push(json!({"range":span(text,p,old),"newText":new}));
                }
                candidate.push_str(&text[old..]);
                overlays.insert(PathBuf::from(file), candidate);
                changes.push(json!({"textDocument":{"uri":key,"version":self.versions.get(&key)},"edits":edits}));
            }
            let (updated, _, revised) = analyze(overlays)?;
            let (_, verified) = jaba_check::check_index(&updated).ok()?;
            let (i, p) = declaration?;
            let decl = revised.files.get(i)?.0 + p;
            let again = member(&updated, &verified, decl, &canonical)?;
            let mut actual = again.sites;
            actual.sort_unstable();
            actual.dedup();
            if again.declaration != decl
                || again.field != group.field
                || actual.len() != expected.len()
            {
                return Some(Value::Null);
            }
            for (at, (i, p)) in actual.into_iter().zip(expected) {
                let (start, file, _) = revised.files.get(i)?;
                if file != &sources.files[i].1 || at != start + p {
                    return Some(Value::Null);
                }
            }
            return Some(json!({"documentChanges":changes}));
        }
        for (id, uses) in index.locals {
            if uses
                .first()
                .is_none_or(|(at, name)| name != &word.s || !(base..base + src.len()).contains(at))
            {
                continue;
            }
            let mut sites = vec![];
            let mut unresolved = false;
            for (at, name) in uses {
                let Some(at) = at.checked_sub(base).filter(|&n| n < src.len()) else {
                    unresolved = true;
                    continue;
                };
                // Reads and interpolation use exact byte positions. A binding
                // may instead point at a modifier preceding the declaration.
                if src.is_char_boundary(at)
                    && jaba_source::canonical(&src[at..end_name(src, at)]) == name
                {
                    sites.push(at);
                } else if let Some(t) = ts[ts.partition_point(|t| t.p < at)..]
                    .iter()
                    .take_while(|t| t.s != "<nl>")
                    .find(|t| t.s == name)
                {
                    sites.push(t.p)
                } else {
                    unresolved = true
                }
            }
            if !sites.contains(&word.p) {
                continue;
            }
            let range = |p| span(src, p, end_name(src, p));
            let location = |p| json!({"uri":uri,"range":range(p)});
            let first = sites[0];
            sites.sort_unstable();
            sites.dedup();
            return Some(match method {
                "textDocument/definition" => location(first),
                "textDocument/references" => json!(
                    sites
                        .iter()
                        .filter(|&&p| p != first || params["context"]["includeDeclaration"] == true)
                        .map(|&p| location(p))
                        .collect::<Vec<_>>()
                ),
                "textDocument/hover" => {
                    use jaba_ir::*;
                    let ty = match ir.types[id] {
                        INT => "پوره شمېره",
                        BOOL => "هو_نه",
                        TEXT => "ليک",
                        CHAR => "حرف",
                        DECIMAL => "اعشاري شمېره",
                        t if t & ARRAY != Ty::EMPTY => "لړۍ",
                        _ => "قسم",
                    };
                    json!({"contents":format!("{} · {ty}",word.s),"range":range(word.p)})
                }
                "textDocument/rename" => {
                    let name = params["newName"].as_str()?;
                    if jaba_input::vocabulary().any(|(_, w)| {
                        w == name && matches!(w, "سم" | "ناسم" | "غلط" | "رښتيا" | "دروغ" | "صحيح")
                    }) || !ident(name)
                        || ts.iter().any(|t| t.s == name)
                        || unresolved
                        || sites.len() > 2048
                        || ast
                            .funcs
                            .iter()
                            .any(|f| f.public && f.params.iter().any(|arg| arg.p == first + base))
                        || ts.iter().any(|t| t.p == word.p && t.s != word.s)
                    {
                        return None;
                    }
                    let mut candidate = src.to_owned();
                    let mut edits = vec![];
                    for &p in sites.iter().rev() {
                        candidate.replace_range(p..end_name(src, p), name);
                        edits.push(json!({"range":range(p),"newText":name}));
                    }
                    let file = if project.is_some() {
                        path(uri)?
                    } else {
                        PathBuf::new()
                    };
                    let (updated, _, _) = analyze(BTreeMap::from([(file, candidate)]))?;
                    let (_, rechecked) = jaba_check::check_index(&updated).ok()?;
                    if !rechecked.locals.get(&id).is_some_and(|group| {
                        group.len() == sites.len() && group.iter().all(|(_, s)| s == name)
                    }) {
                        return None;
                    }
                    self.edit(uri, edits)
                }
                _ => Value::Null,
            });
        }
        None
    }
}

impl Server {
    pub(super) fn linked(
        &self,
        method: &str,
        params: &Value,
        uri: &str,
        word: &Token,
    ) -> Option<Value> {
        if !matches!(
            method,
            "textDocument/rename" | "textDocument/references" | "textDocument/hover"
        ) {
            return None;
        }
        let root = self.project_root(uri)?;
        let file = path(uri)?;
        let project = jaba_project::Project::open(&root).ok()?;
        let deps = project.packages(false).ok()?;
        let mut sources = jaba_project::Sources::default();
        for (key, src) in &self.docs {
            if let Some(p) = path(key) {
                sources.overlays.insert(p, src.clone());
            }
        }
        let ast = project.parse(&mut sources, &deps).ok()?;
        let (_, source, def) = sources.definition(&file, word.p)?;
        if method == "textDocument/hover" {
            let start = source[..def].rfind('\n').map_or(0, |n| n + 1);
            return Some(json!({"contents":source[start..].lines().next()?}));
        }
        let original = &source[def..end_name(source, def)];
        let refs = sources.references(&file, word.p)?;
        if method == "textDocument/references" {
            let mut results = vec![];
            for (filename, text, at, is_def) in refs {
                if !is_def || params["context"]["includeDeclaration"] == true {
                    let dest = url::Url::from_file_path(filename).ok()?;
                    results
                        .push(json!({"uri":dest.as_str(),"range":span(text,at,end_name(text,at))}));
                }
            }
            return Some(json!(results));
        }
        // Preserve explicit aliases. Initiate a rename at the actual name.
        let new = params["newName"].as_str()?;
        if original != word.s
            || !ident(new)
            || original == "شروع"
            || new == "شروع"
            || refs.len() > 2048
        {
            return Some(Value::Null);
        }
        jaba_check::check_all(&ast).ok()?;
        let mut candidate = jaba_project::Sources::default();
        candidate.overlays = sources.overlays.clone();
        let mut changes = BTreeMap::<String, Vec<Value>>::new();
        for (filename, text, at, _) in refs.into_iter().rev() {
            let end = end_name(text, at);
            if &text[at..end] != original {
                continue;
            }
            let dest = Path::new(filename);
            if !dest.canonicalize().ok()?.starts_with(root.join("src")) {
                return Some(Value::Null);
            }
            let url = url::Url::from_file_path(dest).ok()?;
            let key = self
                .docs
                .keys()
                .find(|k| path(k).as_deref() == Some(dest))
                .map_or(url.as_str(), String::as_str);
            if !changes.contains_key(key)
                && jaba_source::scan(text).ok()?.0.iter().any(|t| t.s == new)
            {
                return Some(Value::Null);
            }
            changes
                .entry(key.into())
                .or_default()
                .push(json!({"range":span(text,at,end),"newText":new}));
            candidate
                .overlays
                .entry(dest.into())
                .or_insert_with(|| text.into())
                .replace_range(at..end, new);
        }
        let edited = project.parse(&mut candidate, &deps).ok()?;
        jaba_check::check_all(&edited).ok()?;
        let edits=changes.into_iter().map(|(u,edits)|json!({"textDocument":{"uri":u,"version":self.versions.get(&u)},"edits":edits})).collect::<Vec<_>>();
        Some(json!({"documentChanges":edits}))
    }
}

pub(super) fn hints(src: &str, ts: &[Token], r: &Value) -> Value {
    let (Some(a), Some(b)) = (offset(src, &r["start"]), offset(src, &r["end"])) else {
        return json!([]);
    };
    let Ok(ast) = jaba_syntax::parse(ts.to_vec()) else {
        return json!([]);
    };
    let mut result = vec![];
    for (i, t) in ts.iter().enumerate() {
        if t.s != "(" {
            continue;
        }
        let Some(name) = callee(ts, i) else { continue };
        let Some(f) = ast.funcs.iter().find(|f| f.name == ts[name].s) else {
            continue;
        };
        let mut depth = 0;
        let mut arg = 0;
        let mut start = true;
        for (j, t) in ts.iter().enumerate().skip(i + 1) {
            if t.s == ")" && depth == 0 {
                break;
            }
            if t.s == "," && depth == 0 {
                arg += 1;
                start = true;
                continue;
            }
            if start
                && t.p >= a
                && t.p <= b
                && let Some(param) = f.params.get(arg)
                && t.s != param.name
                && ts.get(j + 1).is_none_or(|n| n.s != "=")
            {
                result.push(json!({"position":pos(src,t.p),"label":format!("{}:",param.name),"kind":2,"paddingRight":true}));
                if result.len() >= 512 {
                    return json!(result);
                }
            }
            start = false;
            match t.s.as_str() {
                "(" | "[" => depth += 1,
                ")" | "]" => depth -= 1,
                _ => (),
            }
        }
    }
    json!(result)
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    #[test]
    fn library_members_and_modules_are_reachable_in_completion_lists() {
        for entry in jaba_catalog::ENTRIES {
            let (module_hint, _) = jaba_input::vocabulary()
                .find(|(_, word)| *word == entry.module)
                .unwrap_or_else(|| panic!("Missing input for {}", entry.module));
            for (prefix, expected) in [(module_hint, entry.module), (entry.roman, entry.name)] {
                let reply = completions(prefix, &[], prefix.len(), prefix, true);
                assert!(
                    reply["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|item| item["insertText"] == expected),
                    "{prefix} must offer {expected}"
                );
            }
        }
    }
}
