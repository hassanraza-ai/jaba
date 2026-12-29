//! Preview by default. Recheck the candidate through in-memory overlays
//! and validate the existing lock offline before replacing any file.
use super::*;
use jaba_project::{Project, Sources};
use std::path::Path;

pub fn run(args: &[String]) -> io::Result<i32> {
    let rule = match args {
        [] => "all",
        [flag, what]
            if flag == "--apply" && matches!(what.as_str(), "compiler" | "bool" | "all") =>
        {
            what.as_str()
        }
        _ => return Err(io::Error::other(HELP)),
    };
    let project = Project::open(Path::new("."))?;
    let deps = project.packages(false)?;
    let mut sources = Sources::default();
    let mut changes = vec![];
    if rule != "bool" {
        changes = project.compiler_upgrade()?;
        if !changes.is_empty() {
            println!(
                "compiler jaba.toml {} → {}",
                project.manifest.package.compiler,
                env!("CARGO_PKG_VERSION")
            );
        }
    }
    if rule != "compiler" {
        for path in tooling::files(&project.root.join("src"))? {
            let old = fs::read_to_string(&path)?;
            let mut new = old.clone();
            let (tokens, _) = match jaba_source::scan(&old) {
                Ok(t) => t,
                Err(errors) => {
                    for e in errors {
                        eprintln!("{}", e.render(&path.to_string_lossy(), &old, "normal"))
                    }
                    return Ok(1);
                }
            };
            for token in tokens.iter().rev() {
                let word = match token.s.as_str() {
                    "رښتيا" | "صحيح" => "سم",
                    "غلط" | "دروغ" => "ناسم",
                    _ => continue,
                };
                let p = token.p;
                if !old[p..].starts_with(&token.s) {
                    continue;
                }
                let (line, col) = jaba_source::loc(&old, p);
                println!("bool {}:{line}:{col} {} → {word}", path.display(), token.s);
                new.replace_range(p..p + token.s.len(), word);
            }
            if old != new {
                sources.overlays.insert(path.clone(), new.clone());
                changes.push((path, old, new));
            }
        }
    }
    if let Err(errors) = project
        .parse(&mut sources, &deps)
        .and_then(|ast| jaba_check::check_all(&ast))
    {
        for e in errors {
            eprintln!("{}", sources.render(e, "normal"))
        }
        return Ok(1);
    }
    if args.is_empty() {
        return Ok(0);
    }
    for (path, old, _) in &changes {
        if path.is_symlink() || fs::read_to_string(path)? != *old {
            return Err(io::Error::other(format!("J6403 {} بدل شو", path.display())));
        }
    }
    for (i, (path, _, new)) in changes.iter().enumerate() {
        if let Err(e) = tooling::replace(path, new) {
            for (file, old, _) in changes[..i].iter().rev() {
                tooling::replace(file, old)?;
            }
            return Err(e);
        }
    }
    Ok(0)
}
