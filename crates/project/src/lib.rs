//! Project discovery is explicit. Only the selected directory supplies
//! configuration. Checking a source file never consults a parent manifest.
mod modules;
mod packages;
pub use modules::{ModuleCache, Sources};
pub use packages::{Packages, package_command};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read},
    path::{Component, Path, PathBuf},
};
const VERSION: &str = env!("CARGO_PKG_VERSION");
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub package: Package,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub foreign: BTreeMap<String, ForeignDecl>,
    #[serde(default)]
    pub dependencies: BTreeMap<String, toml::Value>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub compiler: String,
    pub entry: String,
}
pub struct Project {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub entry: PathBuf,
}
fn validate_name(name: &str) -> io::Result<()> {
    if !jaba_source::ident(name)
        || jaba_source::canonical(name) != name
        || name.len() > 200
        || matches!(name, "src" | "tests" | "target")
    {
        return Err(io::Error::other("J6001 د بنډل دپاره يو سم نوم وليکه"));
    }
    Ok(())
}
fn version(s: &str) -> io::Result<Version> {
    Version::parse(s).map_err(|_| io::Error::other(format!("J6002 ناسمه نسخه «{s}»")))
}
pub fn create(name: &str) -> io::Result<()> {
    create_template(name, "minimal")
}

pub fn create_template(name: &str, kind: &str) -> io::Result<()> {
    use std::io::Write;
    validate_name(name)?;
    const GREETING: &str = "وليکه(\"سلام دنيا\")\n";
    let files: &[(&str, &str)] = match kind {
        "minimal" => &[("src/main.jaba", GREETING)],
        "library" => &[("src/lib.jaba", include_str!("library.jaba"))],
        "test" => &[
            ("src/main.jaba", GREETING),
            ("tests/greeting.jaba", GREETING),
            ("tests/greeting.stdout", "سلام دنيا\n"),
        ],
        "school" => &[
            (
                "src/main.jaba",
                include_str!("../../../examples/school/src/main.jaba"),
            ),
            (
                "src/حساب.jaba",
                include_str!("../../../examples/school/src/حساب.jaba"),
            ),
            (
                "tests/score.jaba",
                include_str!("../../../examples/school/tests/score.jaba"),
            ),
            (
                "tests/score.stdout",
                include_str!("../../../examples/school/tests/score.stdout"),
            ),
        ],
        "service" => &[("src/main.jaba", include_str!("service.jaba"))],
        _ => return Err(io::Error::other("J6001 د پروژې سمه نمونه وټاکه")),
    };
    let path = Path::new(name);
    let manifest = Manifest {
        foreign: Default::default(),
        package: Package {
            name: name.to_string(),
            version: "0.1.0".into(),
            compiler: VERSION.into(),
            entry: files[0].0.into(),
        },
        dependencies: Default::default(),
    };
    let data = toml::to_string(&manifest).map_err(io::Error::other)?;
    fs::create_dir(path)
        .map_err(|e| io::Error::other(format!("J6003 «{name}» جوړ نه شو — {e}")))?;
    fs::create_dir(path.join("src"))?;
    if files.iter().any(|(file, _)| file.starts_with("tests/")) {
        fs::create_dir(path.join("tests"))?;
    }
    fs::File::create_new(path.join("jaba.toml"))?.write_all(data.as_bytes())?;
    for (file, contents) in files {
        let text = contents.replace("__MODULE__", name);
        fs::File::create_new(path.join(file))?.write_all(text.as_bytes())?;
    }
    Ok(())
}
pub fn source_path(root: &Path, path: &Path) -> io::Result<PathBuf> {
    let invalid = || {
        io::Error::other(format!(
            "J6004 د src دننه د .jaba فايل وليکه — {}",
            path.display()
        ))
    };
    if !path.starts_with("src")
        || path.extension().is_none_or(|e| e != "jaba")
        || !path.components().all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(invalid());
    }
    let source_root = root.join("src").canonicalize()?;
    let actual = root
        .join(path)
        .canonicalize()
        .map_err(|e| io::Error::other(format!("J6004 {} — {e}", path.display())))?;
    if source_root != root.join("src") || !actual.starts_with(&source_root) || !actual.is_file() {
        return Err(invalid());
    }
    Ok(actual)
}
impl Project {
    pub fn open(dir: &Path) -> io::Result<Self> {
        let root = dir.canonicalize()?;
        let path = root.join("jaba.toml");
        if !path.is_file() || path.is_symlink() {
            return Err(io::Error::other("J6000 دلته jaba.toml نشته"));
        }
        let mut src = String::new();
        fs::File::open(path)?
            .take(262145)
            .read_to_string(&mut src)?;
        if src.len() > 262144 {
            return Err(io::Error::other("J6002 jaba.toml ډېر لوے دے"));
        }
        let manifest: Manifest =
            toml::from_str(&src).map_err(|e| io::Error::other(format!("J6002 jaba.toml — {e}")))?;
        let package = &manifest.package;
        validate_name(&package.name)?;
        version(&package.version)?;
        if version(&package.compiler)? > version(VERSION)? {
            return Err(io::Error::other(format!(
                "J6005 دې بنډل ته Jaba {} پکار ده، دلته {VERSION} ده",
                package.compiler
            )));
        }
        let entry = source_path(&root, Path::new(&package.entry))?;
        let project = Self {
            root,
            manifest,
            entry,
        };
        project.bindings()?;
        Ok(project)
    }
    pub fn output(&self) -> PathBuf {
        self.root.join(&self.manifest.package.name)
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForeignDecl {
    pub python: Option<String>,
    pub timeout_ms: Option<u32>,
    pub library: String,
    pub symbol: String,
    pub params: Vec<String>,
    pub result: String,
}
impl Project {
    fn bindings(&self) -> io::Result<Vec<jaba_catalog::Foreign>> {
        use jaba_catalog::Shape;
        self.manifest
            .foreign
            .iter()
            .map(|(alias, item)| {
                let invalid = || {
                    io::Error::other(format!(
                        "J6300 د بهرني کار نوم يا قسم وګوره — {alias} ({})",
                        item.symbol
                    ))
                };
                if !jaba_source::ident(alias)
                    || !jaba_source::ident(&item.symbol)
                    || item.library.contains('\0')
                    || item.library.is_empty()
                    || item.params.len() > 64
                    || item
                        .timeout_ms
                        .is_some_and(|v| item.python.is_none() || !(1..=60000).contains(&v))
                    || item
                        .python
                        .as_ref()
                        .is_some_and(|v| v.is_empty() || v.contains('\0'))
                {
                    return Err(invalid());
                }
                let path = self.root.join(&item.library);
                let params = item
                    .params
                    .iter()
                    .map(|t| Shape::native_type(t).ok_or_else(invalid))
                    .collect::<Result<_, _>>()?;
                let result = Shape::native_type(&item.result).ok_or_else(invalid)?;
                let python = item
                    .python
                    .as_ref()
                    .map(|exe| {
                        if Path::new(exe).components().count() > 1 {
                            self.root
                                .join(exe)
                                .to_str()
                                .map(str::to_owned)
                                .ok_or_else(invalid)
                        } else {
                            Ok(exe.to_owned())
                        }
                    })
                    .transpose()?;
                Ok(jaba_catalog::Foreign {
                    python,
                    timeout_ms: item.timeout_ms.unwrap_or(5000),
                    path: path.to_str().ok_or_else(invalid)?.to_owned(),
                    alias: alias.clone(),
                    symbol: item.symbol.clone(),
                    params,
                    result,
                })
            })
            .collect()
    }
}
