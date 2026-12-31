//! Resolve the project graph before type checking. Tokens keep global offsets
//! while each diagnostic and runtime fault uses its original file coordinates.
use super::*;
use jaba_source::{Error, Token, err, ident};
use jaba_syntax::Program;
use std::collections::{BTreeSet, HashMap};
type Parse<T> = Result<T, Vec<Error>>;
type Symbols = BTreeMap<String, String>;
// The language server and project session opt in. Always resolve imports and recheck types:
// identical text can have a different meaning after another file changes.
#[derive(Default)]
pub struct ModuleCache {
    entries: BTreeMap<PathBuf, CachedModule>,
    bytes: usize,
    tokens: usize,
    #[cfg(test)]
    scans: usize,
    #[cfg(test)]
    parses: usize,
}
struct CachedModule {
    text: String,
    tokens: Vec<Token>,
    warnings: Vec<Error>,
    parsed: Option<(Vec<Token>, Program)>,
}
impl ModuleCache {
    fn scan(&mut self, path: &Path, src: &str) -> Parse<(Vec<Token>, Vec<Error>)> {
        if let Some(entry) = self.entries.get(path)
            && entry.text == src
        {
            return Ok((entry.tokens.clone(), entry.warnings.clone()));
        }
        if let Some(old) = self.entries.remove(path) {
            self.bytes -= old.text.len();
            self.tokens -= old.tokens.len();
        }
        #[cfg(test)]
        {
            self.scans += 1;
        }
        let (tokens, warnings) = jaba_source::scan(src)?;
        if src.len() > 4 * 1024 * 1024 || tokens.len() > 100_000 {
            return Ok((tokens, warnings));
        }
        if self.bytes + src.len() > 4 * 1024 * 1024
            || self.tokens + tokens.len() > 100_000
            || self.entries.len() >= 256
        {
            self.entries.clear();
            self.bytes = 0;
            self.tokens = 0;
        }
        self.bytes += src.len();
        self.tokens += tokens.len();
        self.entries.insert(
            path.to_owned(),
            CachedModule {
                text: src.to_owned(),
                tokens: tokens.clone(),
                warnings: warnings.clone(),
                parsed: None,
            },
        );
        Ok((tokens, warnings))
    }
    fn parse(&mut self, path: &Path, linked: Vec<Token>) -> Parse<Program> {
        let Some(entry) = self.entries.get_mut(path) else {
            return jaba_syntax::parse(linked);
        };
        // Equality includes linked names, global byte offsets and documentation.
        if let Some((previous, ast)) = &entry.parsed
            && previous == &linked
        {
            return Ok(ast.clone());
        }
        #[cfg(test)]
        {
            self.parses += 1;
        }
        let ast = jaba_syntax::parse(linked.clone())?;
        entry.parsed = Some((linked, ast.clone()));
        Ok(ast)
    }
}
#[derive(Default)]
pub struct Sources {
    pub cache: Option<ModuleCache>,
    targets: BTreeMap<String, usize>,
    uses: BTreeMap<usize, usize>,
    pub overlays: BTreeMap<PathBuf, String>,
    pub files: Vec<(usize, String, String)>,
    pub warnings: Vec<Error>,
}
impl Sources {
    /// Resolve only editor buffers and builtin modules. No disk or package access.
    pub fn parse_virtual(&mut self) -> Parse<Program> {
        let mut graph = Graph {
            virtual_only: true,
            packages: &Packages::default(),
            sources: self,
            result: Program::default(),
            visiting: Default::default(),
            exports: Default::default(),
            bytes: 0,
        };
        graph.visit(Path::new(""), Path::new("src/main.jaba"), None, 0)?;
        graph.result.source_starts = graph.sources.files.iter().map(|v| v.0).collect();
        graph.result.funcs.sort_by_key(|f| f.p);
        Ok(graph.result)
    }

    pub fn definition(&self, path: &Path, offset: usize) -> Option<(&str, &str, usize)> {
        let (base, _, _) = self
            .files
            .iter()
            .find(|(_, name, _)| Path::new(name) == path)?;
        let target = *self.uses.get(&(base + offset))?;
        let (start, file, src) = self.locate(target);
        Some((file, src, target - start))
    }
    /// Linked source sites for one symbol, including its declaration.
    #[allow(clippy::type_complexity)]
    pub fn references(&self, path: &Path, offset: usize) -> Option<Vec<(&str, &str, usize, bool)>> {
        let (base, _, _) = self
            .files
            .iter()
            .find(|(_, file, _)| Path::new(file) == path)?;
        let target = *self.uses.get(&(base + offset))?;
        Some(
            self.uses
                .iter()
                .filter(|(_, id)| **id == target)
                .map(|(&site, _)| {
                    let (start, file, src) = self.locate(site);
                    (file.as_str(), src.as_str(), site - start, site == target)
                })
                .collect(),
        )
    }
    fn locate(&self, p: usize) -> &(usize, String, String) {
        &self.files[self
            .files
            .partition_point(|(base, _, _)| *base <= p)
            .saturating_sub(1)]
    }
    pub fn render(&self, mut e: Error, mode: &str) -> String {
        let (base, path, src) = self.locate(e.p);
        e.p -= base;
        if let Some(q) = e.related {
            let (other, file, text) = self.locate(q);
            if base == other {
                e.related = Some(q - base)
            } else {
                let (line, col) = jaba_source::loc(text, q - other);
                e.hint = format!("{}  {file}:{line}:{col}", e.hint);
                e.related = None
            }
        }
        e.render(path, src, mode)
    }
}
struct Import {
    member_at: usize,
    p: usize,
    path: String,
    member: Option<String>,
    alias: String,
}
struct Header {
    module: Option<(usize, String, bool)>,
    imports: Vec<Import>,
    tokens: Vec<Token>,
}
fn header(tokens: Vec<Token>) -> Parse<Header> {
    let mut module = None;
    let mut imports = vec![];
    let mut start = 0;
    while let Some(end) = tokens[start..]
        .iter()
        .position(|t| t.s == "<nl>")
        .map(|n| n + start)
    {
        let line = &tokens[start..end];
        let p = tokens[start].p;
        let words: Vec<_> = line.iter().map(|t| t.s.as_str()).collect();
        let bad = || {
            vec![
                err(p, 6010, "د برخې يا راوړلو نوم سم وليکه")
                    .hint("د حساب نه راوړه جمع په_نوم زياتول"),
            ]
        };
        let dotted = |parts: &[&str]| {
            if parts.len() % 2 == 0
                || parts
                    .iter()
                    .enumerate()
                    .any(|(i, n)| if i % 2 == 0 { !ident(n) } else { *n != "." })
            {
                return Err(bad());
            }
            Ok(parts.concat())
        };
        match words.as_slice() {
            ["ښکاره" | "پټ", "برخه", path @ ..] | ["برخه", path @ ..]
                if path.first().is_some_and(|s| ident(s)) =>
            {
                if start != 0 {
                    return Err(bad());
                }
                module = Some((p, dotted(path)?, words[0] == "ښکاره"));
            }
            ["راوړه", ..] | ["د", ..] if words.contains(&"راوړه") && words.get(1) != Some(&"=") =>
            {
                let (main, rename) = match words.as_slice() {
                    [main @ .., "په_نوم", alias] if ident(alias) => (main, Some(*alias)),
                    main => (main, None),
                };
                let (path, member) = match main {
                    ["راوړه", path @ ..] => (dotted(path)?, None),
                    ["د", path @ .., "نه", "راوړه", n] if ident(n) => {
                        (dotted(path)?, Some(n.to_string()))
                    }
                    _ => return Err(bad()),
                };
                let alias = rename
                    .or(member.as_deref())
                    .unwrap_or_else(|| path.rsplit('.').next().unwrap())
                    .to_owned();
                imports.push(Import {
                    member_at: line[main.len() - 1].p,
                    p,
                    path,
                    member,
                    alias,
                });
            }
            _ => break,
        }
        start = end + 1
    }
    Ok(Header {
        module,
        imports,
        tokens: tokens.into_iter().skip(start).collect(),
    })
}
struct Graph<'a> {
    virtual_only: bool,
    packages: &'a Packages,
    sources: &'a mut Sources,
    result: Program,
    visiting: BTreeSet<PathBuf>,
    exports: HashMap<PathBuf, Symbols>,
    bytes: usize,
}
impl Project {
    pub fn parse(&self, sources: &mut Sources, packages: &Packages) -> Parse<Program> {
        let mut graph = Graph {
            virtual_only: false,
            packages,
            sources,
            result: Program::default(),
            visiting: Default::default(),
            exports: Default::default(),
            bytes: 0,
        };
        graph.result.foreign = self
            .bindings()
            .map_err(|e| vec![err(0, 6300, e.to_string())])?;
        graph.visit(&self.root, &self.entry, None, 0)?;
        graph.result.source_starts = graph.sources.files.iter().map(|v| v.0).collect();
        graph.result.funcs.sort_by_key(|f| f.p);
        Ok(graph.result)
    }
}
impl Graph<'_> {
    fn visit(
        &mut self,
        root: &Path,
        path: &Path,
        module: Option<&str>,
        at: usize,
    ) -> Parse<Symbols> {
        if let Some(exports) = self.exports.get(path) {
            return Ok(exports.clone());
        }
        if !self.visiting.insert(path.to_owned()) {
            return Err(vec![err(
                at,
                6011,
                format!("برخه بيا ځان راوړي — {}", path.display()),
            )]);
        }
        if self.visiting.len() > 64
            || self.sources.files.len() >= 256
            || self.bytes > 32 * 1024 * 1024
        {
            return Err(vec![err(at, 6012, "ډېرې برخې دي")]);
        }
        let id = self.sources.files.len();
        let base = self.bytes;
        self.sources
            .files
            .push((base, path.display().to_string(), String::new()));
        let src = &mut self.sources.files[id].2;
        if let Some(overlay) = self.sources.overlays.get(path) {
            src.clone_from(overlay);
        } else if self.virtual_only {
            return Err(vec![err(
                at,
                6017,
                format!("برخه ونه موندل شوه «{}»", path.display()),
            )]);
        } else {
            fs::File::open(path)
                .and_then(|f| f.take(4194305).read_to_string(src))
                .map_err(|e| vec![err(base, 6013, format!("فايل ونه لوستل شو — {e}"))])?;
        }
        if src.len() > 4194304 {
            return Err(vec![err(base, 6012, "فايل د 4 MiB نه لوے دے")]);
        }
        self.bytes += src.len() + 1;
        let shift = |mut e: Error| {
            e.p += base;
            e.related = e.related.map(|q| q + base);
            e
        };
        let (mut tokens, warnings) = match &mut self.sources.cache {
            Some(cache) => cache.scan(path, src),
            None => jaba_source::scan(src),
        }
        .map_err(|es| es.into_iter().map(shift).collect::<Vec<_>>())?;
        self.sources
            .warnings
            .extend(warnings.into_iter().map(shift));
        for t in &mut tokens {
            t.p += base;
            if t.s.starts_with("__jaba_") {
                return Err(vec![err(t.p, 6014, "دا نوم د ژبې دپاره ساتلے شوے دے")]);
            }
        }
        let Header {
            module: decl,
            imports,
            tokens,
        } = header(tokens)?;
        if let Some(expected) = module {
            match decl {
                Some((_, ref name, true)) if name == expected => (),
                Some((p, _, _)) => {
                    return Err(vec![err(p, 6015, format!("ښکاره برخه {expected} وليکه"))]);
                }
                None => {
                    return Err(vec![err(
                        base,
                        6015,
                        format!("ښکاره برخه {expected} وليکه"),
                    )]);
                }
            }
        }
        let mut aliases = BTreeMap::new();
        let mut scope = Symbols::new();
        let mut used = BTreeSet::new();
        if module.is_none() {
            for (i, f) in self.result.foreign.iter().enumerate() {
                used.insert(f.alias.clone());
                scope.insert(f.alias.clone(), format!("__jaba_ffi_{i}"));
            }
        }
        for i in imports {
            if !used.insert(i.alias.clone()) {
                return Err(vec![err(i.p, 6016, format!("تکراري نوم «{}»", i.alias))]);
            }
            let symbols = if let Some((dep, entry)) = self
                .packages
                .entries
                .get(&(root.to_owned(), i.path.clone()))
                .cloned()
            {
                self.visit(&dep, &entry, Some(&i.path), i.p)?
            } else {
                let rel = PathBuf::from("src")
                    .join(i.path.replace('.', "/"))
                    .with_extension("jaba");
                let builtins: Symbols = jaba_catalog::ENTRIES
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.module == i.path)
                    .map(|(n, e)| (e.name.into(), format!("__jaba_std_{n}")))
                    .collect();
                let local = if self.virtual_only {
                    self.sources.overlays.contains_key(&root.join(&rel))
                } else {
                    root.join(&rel).try_exists().unwrap_or(true)
                };
                if !builtins.is_empty() && !local {
                    builtins
                } else {
                    let file = if self.virtual_only {
                        root.join(&rel)
                    } else {
                        source_path(root, &rel).map_err(|_| {
                            vec![
                                err(i.p, 6017, format!("برخه ونه موندل شوه «{}»", i.path))
                                    .hint(rel.display().to_string()),
                            ]
                        })?
                    };
                    if file != root.join(&rel) {
                        return Err(vec![err(i.p, 6017, "د برخې اصلي فايل وکاروه")]);
                    }
                    self.visit(root, &file, Some(&i.path), i.p)?
                }
            };
            if let Some(member) = i.member {
                let name = symbols
                    .get(&member)
                    .ok_or_else(|| vec![private(i.p, &member)])?;
                if let Some(target) = self.sources.targets.get(name) {
                    self.sources.uses.insert(i.member_at, *target);
                }
                scope.insert(i.alias, name.clone());
            } else {
                aliases.insert(i.alias, symbols);
            }
        }
        // Allocate unforgeable, parser-compatible symbols for declarations in
        // each file. The receiver's method names remain local to the type.
        let mut public = Symbols::new();
        let mut declared = BTreeSet::new();
        let mut method_names = BTreeSet::new();
        let mut depth = 0;
        for (i, t) in tokens.iter().enumerate() {
            match t.s.as_str() {
                "<in>" => depth += 1,
                "<out>" => depth -= 1,
                "کار_وکړه" if depth > 0 => {
                    // A method may share a spelling with a module function.
                    // Preserve its declaration just as we preserve .method calls.
                    method_names.insert(i + 1);
                }
                "کار_وکړه" | "جوړ_کړه" | "انتخاب" | "خاصيت" if depth == 0 =>
                {
                    let Some(n) = tokens.get(i + 1).filter(|n| ident(&n.s)) else {
                        continue;
                    };
                    if used.contains(&n.s) {
                        return Err(vec![err(n.p, 6016, format!("تکراري نوم «{}»", n.s))]);
                    }
                    if n.s == "شروع" && module.is_some() {
                        return Err(vec![err(n.p, 6019, "شروع صرف د پيل په فايل کښې وليکه")]);
                    }
                    let name = if n.s == "شروع" {
                        n.s.clone()
                    } else {
                        format!("__jaba_{id}_{}", n.s)
                    };
                    self.sources.targets.insert(name.clone(), n.p);
                    declared.insert(name.clone());
                    scope.insert(n.s.clone(), name.clone());
                    if i > 0 && tokens[i - 1].s == "ښکاره" {
                        public.insert(n.s.clone(), name);
                    }
                }
                _ => (),
            }
        }
        let mut linked = vec![];
        let mut i = 0;
        while i < tokens.len() {
            let mut t = tokens[i].clone();
            let prev = i.checked_sub(1).map(|j| tokens[j].s.as_str());
            if prev != Some(".") && !method_names.contains(&i) {
                if let Some(m) = aliases.get(&t.s).filter(|_| {
                    !matches!(t.s.as_str(), "ليک" | "لړۍ" | "قاموس" | "ټولګه")
                        || tokens.get(i + 1).is_some_and(|t| t.s == ".")
                }) {
                    if tokens.get(i + 1).is_none_or(|d| d.s != ".") {
                        return Err(vec![err(t.p, 6016, "د برخې سره د کار نوم وليکه")]);
                    }
                    let n = tokens.get(i + 2).ok_or_else(|| vec![private(t.p, &t.s)])?;
                    t.p = n.p;
                    t.s = m.get(&n.s).ok_or_else(|| vec![private(n.p, &n.s)])?.clone();
                    i += 2
                } else if let Some(n) = scope.get(&t.s) {
                    if tokens
                        .get(i + 1)
                        .is_some_and(|t| matches!(t.s.as_str(), "=" | "برابر" | ":"))
                    {
                        return Err(vec![err(t.p, 6016, format!("تکراري نوم «{}»", t.s))]);
                    }
                    t.s = n.clone();
                }
            }
            if let Some(&target) = self.sources.targets.get(&t.s) {
                self.sources.uses.insert(t.p, target);
            }
            linked.push(t);
            i += 1
        }
        let ast = match &mut self.sources.cache {
            Some(cache) => cache.parse(path, linked)?,
            None => jaba_syntax::parse(linked)?,
        };
        if module.is_some() {
            if let Some(s) = ast.top.first() {
                return Err(vec![err(s.0, 6019, "په برخه کښې کار يا قسم وليکه")]);
            }
        }
        for imp in &ast.implementations {
            if !declared.contains(&imp.target) {
                return Err(vec![err(imp.p, 6018, "خاصيت د خپل قسم سره عملي کړه")]);
            }
        }
        self.result.applications.extend(ast.applications);
        self.result.argument_labels.extend(ast.argument_labels);
        self.result.funcs.extend(ast.funcs);
        self.result.top.extend(ast.top);
        self.result.traits.extend(ast.traits);
        self.result.implementations.extend(ast.implementations);
        for d in ast.defs {
            if d.name.contains('[') && self.result.defs.iter().any(|other| other.name == d.name) {
                continue;
            }
            self.result.defs.push(d)
        }
        self.visiting.remove(path);
        self.exports.insert(path.to_owned(), public.clone());
        Ok(public)
    }
}
fn private(p: usize, n: &str) -> Error {
    err(p, 6018, format!("«{n}» پټ دے يا نشته")).hint("ښکاره کار_وکړه")
}

#[cfg(test)]
mod cache_tests {
    use super::*;
    #[test]
    fn selective_edits_and_offset_changes() {
        let mut cache = ModuleCache::default();
        let mut overlays = BTreeMap::from([
            (
                PathBuf::from("src/main.jaba"),
                "راوړه a\nراوړه b\nوليکه(a.f() + b.g())\n".to_string(),
            ),
            (
                PathBuf::from("src/a.jaba"),
                "ښکاره برخه a\nښکاره کار_وکړه f()\n    1\n".to_string(),
            ),
            (
                PathBuf::from("src/b.jaba"),
                "ښکاره برخه b\nښکاره کار_وکړه g()\n    2\n".to_string(),
            ),
        ]);
        for (tail, scans, parses) in [("1", 3, 3), ("3", 4, 4), ("30", 5, 6), ("30", 5, 6)] {
            overlays.insert(
                "src/a.jaba".into(),
                format!("ښکاره برخه a\nښکاره کار_وکړه f()\n    {tail}\n"),
            );
            let mut files = Sources {
                overlays: overlays.clone(),
                cache: Some(cache),
                ..Default::default()
            };
            let warm = files.parse_virtual().unwrap();
            let cold = Sources {
                overlays: overlays.clone(),
                ..Default::default()
            }
            .parse_virtual()
            .unwrap();
            assert_eq!(format!("{warm:?}"), format!("{cold:?}"));
            cache = files.cache.take().unwrap();
            assert_eq!((cache.scans, cache.parses), (scans, parses));
        }
        // A removed export must not be satisfied by the previous module.
        overlays.insert(
            "src/a.jaba".into(),
            "ښکاره برخه a\nکار_وکړه f()\n    30\n".into(),
        );
        let mut files = Sources {
            overlays,
            cache: Some(cache),
            ..Default::default()
        };
        assert_eq!(files.parse_virtual().unwrap_err()[0].code, 6018);
    }
}
