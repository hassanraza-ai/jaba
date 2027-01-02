//! The resolver is used only by explicit package commands. Builds replay a
//! lock without running any transport or consulting a registry index.
use super::*;
use semver::VersionReq;
use sha2::{Digest, Sha256};
use std::{
    env,
    io::Write,
    process::{Command, Stdio},
};
type Result<T> = io::Result<T>;
type Candidate = (String, Option<String>, String, PathBuf);
type Map<T> = BTreeMap<String, T>;
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(deny_unknown_fields)]
struct Lock {
    manifest: String,
    packages: Map<Pin>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Pin {
    version: String,
    source: String,
    revision: Option<String>,
    checksum: String,
    tree: String,
    requires: Vec<String>,
}
#[derive(Deserialize, Serialize, Default, Clone, Debug)]
#[serde(deny_unknown_fields)]
struct Spec {
    version: Option<String>,
    path: Option<String>,
    github: Option<String>,
    rev: Option<String>,
}
#[derive(Clone)]
struct Request {
    parent: PathBuf,
    name: String,
    spec: Spec,
    via: String,
    chain: Vec<String>,
}
#[derive(Default, Clone)]
pub struct Packages {
    // (requesting package root, direct dependency) -> library location
    pub(crate) entries: BTreeMap<(PathBuf, String), (PathBuf, PathBuf)>,
}
fn issue(s: impl Into<String>) -> io::Error {
    io::Error::other(s.into())
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn read(path: &Path, limit: u64) -> Result<Vec<u8>> {
    if !path.is_file() || path.is_symlink() {
        return Err(issue(format!("J6020 فايل نشته — {}", path.display())));
    }
    let mut data = vec![];
    fs::File::open(path)?
        .take(limit + 1)
        .read_to_end(&mut data)?;
    if data.len() as u64 > limit {
        return Err(issue("J6020 فايل ډېر لوے دے"));
    }
    Ok(data)
}
fn files(dir: &Path) -> Result<Vec<String>> {
    let mut todo = vec![dir.join("src")];
    let mut names = vec!["jaba.toml".into()];
    let mut count = 0;
    while let Some(d) = todo.pop() {
        if d.is_symlink() {
            return Err(issue("J6020 د بنډل دننه اصلي فايل وکاروه"));
        }
        for f in fs::read_dir(&d)? {
            count += 1;
            let p = f?.path();
            if count > 4096 || p.is_symlink() {
                return Err(issue("J6020 د بنډل فايلونه سم نه دي"));
            }
            if p.is_dir() {
                todo.push(p)
            } else if p.extension().is_some_and(|x| x == "jaba") {
                names.push(
                    p.strip_prefix(dir)
                        .unwrap()
                        .to_str()
                        .ok_or_else(|| issue("UTF-8"))?
                        .replace(std::path::MAIN_SEPARATOR, "/"),
                )
            }
        }
    }
    names.sort();
    Ok(names)
}
fn tree(dir: &Path) -> Result<String> {
    let mut h = Sha256::new();
    let mut size = 0;
    for name in files(dir)? {
        let data = read(&dir.join(&name), 4194304)?;
        size += data.len();
        if size > 33554432 {
            return Err(issue("J6020 بنډل ډېر لوے دے"));
        }
        h.update((name.len() as u64).to_be_bytes());
        h.update(name);
        h.update((data.len() as u64).to_be_bytes());
        h.update(data);
    }
    Ok(format!("{:x}", h.finalize()))
}
fn requests(project: &Project, chain: &[String]) -> Result<Vec<Request>> {
    let mut out = vec![];
    for (name, v) in &project.manifest.dependencies {
        validate_name(name)?;
        let s: Spec = if let Some(t) = v.as_str() {
            Spec {
                version: Some(t.into()),
                ..Default::default()
            }
        } else {
            v.clone().try_into().map_err(io::Error::other)?
        };
        if s.path.is_some() && s.github.is_some() || s.github.is_none() && s.rev.is_some() {
            return Err(issue("J6021 د بنډل يوه سرچينه وليکه"));
        }
        if let Some(g) = &s.github {
            if g.split('/').count() != 2
                || g.split('/').any(|v| !safe(v))
                || s.rev.as_ref().is_some_and(|v| !safe(v))
            {
                return Err(issue("J6021 د GitHub نوم سم نه دے"));
            }
        }
        let via = format!(
            "{} -> {name} {}",
            chain.join(" -> "),
            s.version.as_deref().unwrap_or("*")
        );
        if chain.contains(name) {
            return Err(issue(format!("J6022 د بنډلونو کړۍ — {via}")));
        }
        out.push(Request {
            parent: project.root.clone(),
            name: name.clone(),
            spec: s,
            via,
            chain: chain.to_vec(),
        })
    }
    Ok(out)
}
fn safe(s: &str) -> bool {
    !s.is_empty()
        && !matches!(s, "." | "..")
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
fn cache() -> Result<PathBuf> {
    env::var_os("JABA_CACHE")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .or_else(|| env::var_os("USERPROFILE"))
                .map(|v| PathBuf::from(v).join(".cache/jaba"))
        })
        .ok_or_else(|| issue("JABA_CACHE"))
}
fn digest_ok(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|c| c.is_ascii_hexdigit())
}
fn transport(args: &[&str]) -> Result<String> {
    // Pass the file list over stdin, including on systems with short command lines.
    let payload = serde_json::to_vec(args).map_err(io::Error::other)?;
    let mut child = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args([
            "-I",
            "-X",
            "utf8",
            "-c",
            concat!(
                include_str!("registry.py"),
                "\n",
                include_str!("transport.py")
            ),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let sent = child.stdin.take().unwrap().write_all(&payload);
    let result = child.wait_with_output()?;
    if !result.status.success() {
        return Err(issue(format!(
            "J6023 {}",
            String::from_utf8_lossy(&result.stderr).trim()
        )));
    }
    sent?;
    Ok(String::from_utf8(result.stdout)
        .map_err(io::Error::other)?
        .trim()
        .to_owned())
}
fn text(p: &Path) -> Result<&str> {
    p.to_str().ok_or_else(|| issue("UTF-8"))
}
fn atomic(path: &Path, src: &str) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    tmp.write_all(src.as_bytes())?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}
#[derive(Deserialize)]
struct Release {
    checksum: String,
    compiler: Option<String>,
}
fn host_target() -> String {
    format!("{}-{}", env::consts::OS, env::consts::ARCH)
}

struct Resolver<'a> {
    root: &'a Path,
    old: Lock,
    refresh: bool,
    locked: bool,
    offline: bool,
    attempts: usize,
}
#[derive(Clone, Default)]
struct State {
    selected: Map<Pin>,
    origins: Map<String>,
    deps: Packages,
}
impl Resolver<'_> {
    fn candidates(&self, r: &Request, req: &VersionReq) -> Result<Vec<Candidate>> {
        let s = &r.spec;
        if let Some(local) = &s.path {
            if !r.parent.starts_with(self.root) || Path::new(local).is_absolute() {
                return Err(issue(format!("J6024 ناسمه لاره — {}", r.via)));
            }
            let dir = r
                .parent
                .join(local)
                .canonicalize()
                .map_err(|_| issue(format!("J6020 {} — {local}", r.via)))?;
            let rel = dir
                .strip_prefix(self.root)
                .map_err(|_| issue(format!("J6024 ناسمه لاره — {}", r.via)))?;
            return Ok(vec![(
                format!("path:{}", text(rel)?),
                None,
                String::new(),
                dir,
            )]);
        }
        let base = cache()?;
        let old = self.old.packages.get(&r.name);
        let source = if let Some(g) = &s.github {
            format!("https://github.com/{g}")
        } else if self.locked || self.offline {
            old.ok_or_else(|| issue(format!("J6025 بنډل په لاک کښې نشته — {}", r.name)))?
                .source
                .clone()
        } else {
            env::var("JABA_REGISTRY").map_err(|_| issue("J6023 JABA_REGISTRY وټاکه"))?
        };
        if let Some(pin) = old.filter(|p| {
            !self.refresh
                && p.source == source
                && version(&p.version).is_ok_and(|v| req.matches(&v))
        }) {
            if pin.revision.is_some() != s.github.is_some()
                || !digest_ok(&pin.checksum, 64)
                || pin.revision.as_ref().is_some_and(|x| !digest_ok(x, 40))
            {
                return Err(issue("J6025 ناسم لاک"));
            }
            let dir = base.join(&pin.checksum);
            if !dir.is_dir() || dir.is_symlink() {
                return Err(issue(format!(
                    "J6026 بنډل په زېرمه کښې نشته — {} {}",
                    r.name, pin.version
                )));
            }
            return Ok(vec![(
                source,
                pin.revision.clone(),
                pin.checksum.clone(),
                dir,
            )]);
        }
        if self.locked || self.offline {
            return Err(issue(format!("J6025 لاک تازه کړه — {}", r.via)));
        }
        fs::create_dir_all(&base)?;
        if let Some(g) = &s.github {
            let output = transport(&[
                "github",
                g,
                s.rev.as_deref().unwrap_or("HEAD"),
                text(&base)?,
            ])?;
            let (rev, sum) = output
                .split_once(' ')
                .ok_or_else(|| issue("J6023 GitHub"))?;
            if !digest_ok(rev, 40) || !digest_ok(sum, 64) {
                return Err(issue("J6023 GitHub"));
            }
            Ok(vec![(source, Some(rev.into()), sum.into(), base.join(sum))])
        } else {
            let target = host_target();
            let index: Map<Release> =
                serde_json::from_str(&transport(&["index", &source, &r.name, &target])?)
                    .map_err(io::Error::other)?;
            let mut versions = vec![];
            for (v, release) in index {
                if let Some(min) = release.compiler {
                    if version(&min)? > version(VERSION)? {
                        continue;
                    }
                }
                let sum = release.checksum;
                let v = version(&v)?;
                if req.matches(&v) && digest_ok(&sum, 64) {
                    versions.push((v, sum))
                }
            }
            versions.sort_by(|a, b| b.0.cmp(&a.0));
            Ok(versions
                .into_iter()
                .map(|(v, sum)| {
                    (
                        source.clone(),
                        Some(v.to_string()),
                        sum.clone(),
                        base.join(sum),
                    )
                })
                .collect())
        }
    }
    fn solve(&mut self, mut pending: Vec<Request>, state: State) -> Result<State> {
        self.attempts += 1;
        if self.attempts > 4096
            || state.selected.len() > 128
            || pending.len() + state.deps.entries.len() > 512
        {
            return Err(issue("J6027 ډېر بنډلونه دي"));
        }
        let Some(r) = pending.pop() else {
            return Ok(state);
        };
        let req = VersionReq::parse(r.spec.version.as_deref().unwrap_or("*"))
            .map_err(|e| issue(format!("J6021 {} — {e}", r.via)))?;
        let mut failure = issue(format!(
            "J6028 نسخې سمون نه خوري — {} — {}",
            state.origins.get(&r.name).map_or("", String::as_str),
            r.via
        ));
        // The same package may be reached by several dependency paths.
        // Check the version chosen on this branch before trying an old pin.
        let registry = r.spec.path.is_none() && r.spec.github.is_none();
        let candidates = if let Some(pin) = state
            .selected
            .get(&r.name)
            .filter(|p| registry && p.revision.is_none() && !p.source.starts_with("path:"))
        {
            if !req.matches(&version(&pin.version)?) {
                return Err(failure);
            }
            vec![(
                pin.source.clone(),
                None,
                pin.checksum.clone(),
                cache()?.join(&pin.checksum),
            )]
        } else {
            self.candidates(&r, &req)?
        };
        for (source, mut revision, sum, dir) in candidates {
            let published = if registry && revision.is_some() {
                revision.take()
            } else {
                None
            };
            if let Some(v) = &published {
                if self.old.packages.get(&r.name).is_some_and(|old| {
                    old.source == source && old.version == *v && old.checksum != sum
                }) {
                    return Err(issue(format!(
                        "J6023 د خپرې شوې نسخې فايل بدل شوے دے — {} {v}",
                        r.name
                    )));
                }
                transport(&[
                    "fetch",
                    &source,
                    &r.name,
                    v,
                    &sum,
                    text(&cache()?)?,
                    &host_target(),
                ])?;
            }
            let project = Project::open(&dir)?;
            if r.spec.path.is_none()
                && requests(&project, &[])?
                    .iter()
                    .any(|v| v.spec.path.is_some())
            {
                return Err(issue("J6024 د زېرمې ځايي بنډل نه منل کېږي"));
            }
            let p = &project.manifest.package;
            if p.name != r.name
                || !req.matches(&version(&p.version)?)
                || published.as_ref().is_some_and(|v| v != &p.version)
            {
                continue;
            }
            let fingerprint = tree(&dir)?;
            let pin = Pin {
                source,
                revision,
                version: p.version.clone(),
                checksum: if sum.is_empty() {
                    fingerprint.clone()
                } else {
                    sum
                },
                tree: fingerprint,
                requires: project.manifest.dependencies.keys().cloned().collect(),
            };
            if let Some(old) = self.old.packages.get(&r.name) {
                if r.spec.path.is_none() && old.checksum == pin.checksum && old.tree != pin.tree {
                    return Err(issue(format!("J6029 د بنډل فايلونه بدل شوي — {}", r.name)));
                }
            }
            let mut new = state.clone();
            let mut next = pending.clone();
            if let Some(existing) = new.selected.get(&r.name) {
                if existing != &pin {
                    continue;
                }
            } else {
                new.selected.insert(r.name.clone(), pin);
                new.origins.insert(r.name.clone(), r.via.clone());
                let mut chain = r.chain.clone();
                chain.push(r.name.clone());
                next.extend(requests(&project, &chain)?)
            }
            new.deps.entries.insert(
                (r.parent.clone(), r.name.clone()),
                (project.root, project.entry),
            );
            match self.solve(next, new) {
                Ok(done) => return Ok(done),
                Err(e) => failure = e,
            }
        }
        Err(failure)
    }
}
fn resolve(
    project: &Project,
    src: &str,
    locked: bool,
    refresh: bool,
    offline: bool,
) -> Result<(Packages, Lock, Lock)> {
    let path = project.root.join("jaba.lock");
    let manifest = hash(src.as_bytes());
    let old = if path.try_exists()? {
        let data = String::from_utf8(read(&path, 1048576)?).map_err(io::Error::other)?;
        toml::from_str::<Lock>(&data).map_err(|_| issue("J6025 ناسم jaba.lock"))?
    } else {
        Lock::default()
    };
    if locked && old.manifest != manifest {
        return Err(issue("J6025 jaba.toml بدل شوے دے، jaba taza_ka وچلوه"));
    }
    let pending = requests(
        project,
        std::slice::from_ref(&project.manifest.package.name),
    )?;
    let mut resolver = Resolver {
        root: &project.root,
        old,
        refresh,
        locked,
        offline,
        attempts: 0,
    };
    let state = match resolver.solve(pending.clone(), State::default()) {
        Err(e) if !locked && !offline && !refresh && e.to_string().starts_with("J6028") => {
            resolver.refresh = true;
            resolver.solve(pending, State::default())?
        }
        other => other?,
    };
    let lock = Lock {
        manifest,
        packages: state.selected,
    };
    if locked && resolver.old != lock {
        return Err(issue("J6025 بنډلونه بدل شوي، jaba taza_ka وچلوه"));
    }
    let mut remaining: BTreeMap<_, _> = lock.packages.iter().collect();
    while !remaining.is_empty() {
        let leaves: Vec<_> = remaining
            .iter()
            .filter_map(|(&n, p)| {
                p.requires
                    .iter()
                    .all(|d| !remaining.contains_key(d))
                    .then_some(n)
            })
            .collect();
        if leaves.is_empty() {
            return Err(issue("J6022 د بنډلونو کړۍ"));
        }
        for n in leaves {
            remaining.remove(n);
        }
    }
    Ok((state.deps, resolver.old, lock))
}
impl Project {
    pub fn packages(&self, locked: bool) -> Result<Packages> {
        let lock = self.root.join("jaba.lock");
        if !locked && !lock.try_exists()? && self.manifest.dependencies.is_empty() {
            return Ok(Packages::default());
        }
        let src = fs::read_to_string(self.root.join("jaba.toml"))?;
        Ok(resolve(self, &src, true, false, true)?.0)
    }
}
fn publish(project: &Project, args: &[String]) -> Result<()> {
    if !args.is_empty() && args != ["--dry-run"] && args != ["--publish"] && args != ["--private"] {
        return Err(issue("jaba khpor_ka [--dry-run | --private | --publish]"));
    }
    let p = &project.manifest.package;
    if requests(project, std::slice::from_ref(&p.name))?
        .iter()
        .any(|r| r.spec.path.is_some())
    {
        return Err(issue("J6030 ځايي بنډل نه شي خپرېدے"));
    }
    project.packages(false)?;
    let list = files(&project.root)?;
    tree(&project.root)?;
    for item in project.manifest.foreign.values() {
        if !list.contains(&item.library) {
            eprintln!("پام — «{}» په بنډل کښې نشته", item.library);
        }
    }
    for path in &list {
        println!("{path}")
    }
    if args == ["--publish"] || args == ["--private"] {
        let registry = env::var("JABA_REGISTRY").map_err(|_| issue("J6030 JABA_REGISTRY"))?;
        let manifest = serde_json::to_string(&list).map_err(io::Error::other)?;
        let result = if args == ["--private"] {
            transport(&[
                "operator", &registry, "publish", &p.name, &p.version, &manifest,
            ])?
        } else {
            transport(&["publish", &registry, &p.name, &p.version, &manifest])?
        };
        println!("{result}")
    }
    Ok(())
}
fn registry_command(args: &[String]) -> Result<()> {
    let base = env::var("JABA_REGISTRY").map_err(|_| issue("J6023 JABA_REGISTRY وټاکه"))?;
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["laton" | "لټون", rest @ ..] if rest.len() <= 1 => {
            transport(&["operator", &base, "search", rest.first().unwrap_or(&"")])?
        }
        ["tarikh" | "تاريخ", name] => {
            validate_name(name)?;
            transport(&["operator", &base, "audit", name])?
        }
        [
            action @ ("band_ka" | "بند_کړه" | "bya_ka" | "بيا_کړه"),
            name,
            v,
            reason,
        ] => {
            validate_name(name)?;
            version(v)?;
            let op = if matches!(*action, "band_ka" | "بند_کړه") {
                "withdraw"
            } else {
                "restore"
            };
            transport(&["operator", &base, op, name, v, reason])?
        }
        _ => {
            return Err(issue(
                "J6030 jaba zerma laton [TEXT] | tarikh NAME | band_ka / bya_ka NAME VERSION REASON",
            ));
        }
    };
    if !result.is_empty() {
        println!("{result}");
    }
    Ok(())
}

fn preview(old: &Lock, new: &Lock) {
    println!("د بدلونونو کتنه — jaba.lock نه بدلېږي");
    let describe = |pin: Option<&Pin>| match pin {
        Some(p) => format!("{} [{} {}]", p.version, p.source, p.checksum),
        None => "—".into(),
    };
    let names: std::collections::BTreeSet<_> =
        old.packages.keys().chain(new.packages.keys()).collect();
    for name in names {
        let before = old.packages.get(name);
        let after = new.packages.get(name);
        if before != after {
            println!("{name} {} -> {}", describe(before), describe(after));
        }
    }
}

pub fn package_command(cmd: &str, args: &[String]) -> Result<()> {
    if matches!(cmd, "zerma" | "زېرمه") {
        return registry_command(args);
    }
    let mut project = Project::open(Path::new("."))?;
    if matches!(cmd, "خپور_کړه" | "khpor_ka") {
        return publish(&project, args);
    }
    let update = matches!(cmd, "تازه_کړه" | "taza_ka");
    let path = project.root.join("jaba.toml");
    let original = fs::read_to_string(&path)?;
    let mut src = original.clone();
    let usage = || {
        issue("jaba shamil_ka NAME [--path DIR | --github OWNER/REPO] [--version REQ] [--rev REF]")
    };
    let offline = args.iter().any(|a| a == "--offline");
    if update {
        if args.iter().any(|v| v != "--offline" && v != "--dry-run") {
            return Err(issue("jaba taza_ka [--offline] [--dry-run]"));
        }
    } else {
        let mut args = args.iter().filter(|x| x.as_str() != "--offline");
        let n = args.next().ok_or_else(usage)?;
        validate_name(n)?;
        let mut doc = src
            .parse::<toml_edit::DocumentMut>()
            .map_err(io::Error::other)?;
        if !doc.contains_key("dependencies") {
            doc["dependencies"] = toml_edit::Item::Table(toml_edit::Table::new())
        }
        let deps = doc["dependencies"].as_table_like_mut().ok_or_else(usage)?;
        if matches!(cmd, "لرې_کړه" | "lare_ka") {
            if args.next().is_some() || deps.remove(n).is_none() {
                return Err(issue("J6021 د بنډل نوم وګوره"));
            }
        } else {
            if deps.contains_key(n) {
                return Err(issue("J6021 دا بنډل شته"));
            }
            let mut t = toml_edit::InlineTable::new();
            while let Some(flag) = args.next() {
                if !matches!(flag.as_str(), "--path" | "--github" | "--version" | "--rev")
                    || t.contains_key(&flag[2..])
                {
                    return Err(usage());
                }
                let v = args.next().ok_or_else(usage)?;
                t.insert(&flag[2..], v.as_str().into());
            }
            let value = if t.is_empty() {
                toml_edit::value("*")
            } else {
                toml_edit::value(t)
            };
            deps.insert(n, value);
        }
        src = doc.to_string();
        project.manifest = toml::from_str(&src).map_err(io::Error::other)?;
    }
    let (_, old, proposed) = resolve(&project, &src, false, update && !offline, offline)?;
    let lock = project.root.join("jaba.lock");
    if update && args.iter().any(|v| v == "--dry-run") {
        preview(&old, &proposed);
        return Ok(());
    }
    let resolved = toml::to_string_pretty(&proposed).map_err(io::Error::other)?;
    if src != original {
        atomic(&path, &src)?
    }
    if let Err(e) = atomic(&lock, &resolved) {
        if src != original {
            atomic(&path, &original)?
        }
        return Err(e);
    }
    println!("jaba.lock جوړ شو");
    Ok(())
}

impl Project {
    /// Preserve formatting and pins. Only the required compiler version
    /// changes, so an existing verified lock needs a new manifest digest.
    pub fn compiler_upgrade(&self) -> Result<Vec<(PathBuf, String, String)>> {
        if self.manifest.package.compiler == VERSION {
            return Ok(vec![]);
        }
        let manifest = self.root.join("jaba.toml");
        let old = fs::read_to_string(&manifest)?;
        let doc = toml_edit::ImDocument::parse(&old).map_err(io::Error::other)?;
        let span = doc["package"]["compiler"]
            .span()
            .ok_or_else(|| issue("J6002 compiler"))?;
        let mut new = old.clone();
        new.replace_range(span, &format!("\"{VERSION}\""));
        let mut changes = vec![];
        let lock = self.root.join("jaba.lock");
        if lock.try_exists()? {
            self.packages(true)?;
            let original = fs::read_to_string(&lock)?;
            let mut entries: Lock = toml::from_str(&original).map_err(io::Error::other)?;
            entries.manifest = hash(new.as_bytes());
            changes.push((
                lock,
                original,
                toml::to_string_pretty(&entries).map_err(io::Error::other)?,
            ));
        }
        changes.push((manifest, old, new));
        Ok(changes)
    }
}
