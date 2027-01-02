use jaba_codegen::DISTRIBUTION;

mod editor;
mod health;
mod migrate;
mod repl;
mod server;
mod session;
mod tooling;
use jaba_source::{Error, err};
use std::{
    env, fs,
    io::{self, Read, Write},
    path::PathBuf,
    process::ExitCode,
};

const HELP: &str = "Jaba · ژبه
مرسته       jaba mrasta
حالت        jaba halat [--native] [--json] [--show-paths]
اېډيټر       jaba editor [--json | CLIENT [--connect | --disconnect]]
نوی          jaba naway salam [--template minimal|library|test|school|service]
وازمويه     jaba wazmoya [--locked] [--release] [--filter TEXT] [--repeat N] [--bench]
سينګار_کړه  jaba singar_ka [--check] [file.jaba]
کره_کړه     jaba kara_ka [file.jaba]
سندونه      jaba sanaduna [file.jaba]
خدمتګار    jaba khidmatgar
تمرين       jaba tamreen
بدلول        jaba badlawal [--apply compiler|bool|all]
پلټنه        jaba palatana [file.jaba]
کتابتون     jaba kitabtoon [NAME]
شامل_کړه    jaba shamil_ka NAME [--path DIR | --github OWNER/REPO] [--version REQ]
لرې_کړه      jaba lare_ka NAME
تازه_کړه    jaba taza_ka [--offline] [--dry-run]
خپور_کړه    jaba khpor_ka [--dry-run | --private | --publish]
زېرمه       jaba zerma laton [TEXT] | tarikh NAME
            jaba zerma band_ka / bya_ka NAME VERSION REASON
بنډل        jaba wagora | jaba jor kra | jaba wachalawa
وليکه       jaba walika salam.jaba
وګوره       jaba wagora salam.jaba
جوړ کړه     jaba jor kra salam.jaba [-o app] [--release] [--library]
جوړ کړه     jaba jor kra --session
وچلوه      jaba wachalawa salam.jaba [--release] [-- ...]
--diagnostics=normal|beginner|expert|machine
--version";
fn main() -> ExitCode {
    match std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(cli)
    {
        Ok(h) => match h.join() {
            Ok(Ok(c)) => ExitCode::from(c as u8),
            Ok(Err(e)) => {
                eprintln!("غلطي — {e}");
                ExitCode::from(2)
            }
            Err(_) => ExitCode::from(4),
        },
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(4)
        }
    }
}
fn cli() -> io::Result<i32> {
    let mut args = env::args_os()
        .skip(1)
        .map(|s| s.into_string().map_err(|_| io::Error::other("UTF-8")))
        .collect::<io::Result<Vec<_>>>()?
        .into_iter();
    let cmd = args.next().unwrap_or_default();
    let action = match cmd.as_str() {
        "" | "mrasta" | "مرسته" | "--help" => {
            println!("{HELP}");
            return Ok(0);
        }
        "اېډيټر" | "editor" => return editor::run(&args.collect::<Vec<_>>()),
        "حالت" | "halat" => return health::run(args),
        "نوی" | "naway" => {
            let name = args.next().ok_or_else(|| io::Error::other(HELP))?;
            let rest = args.collect::<Vec<_>>();
            match rest.as_slice() {
                [] => jaba_project::create(&name)?,
                [flag, kind] if flag == "--template" => {
                    jaba_project::create_template(&name, kind)?;
                }
                _ => return Err(io::Error::other(HELP)),
            }
            println!("«{name}» جوړ شو");
            return Ok(0);
        }
        "شامل_کړه" | "shamil_ka" | "لرې_کړه" | "lare_ka" | "تازه_کړه" | "taza_ka" | "خپور_کړه"
        | "khpor_ka" | "زېرمه" | "zerma" => {
            jaba_project::package_command(&cmd, &args.collect::<Vec<_>>())?;
            return Ok(0);
        }
        "بدلول" | "badlawal" => return migrate::run(&args.collect::<Vec<_>>()),
        "تمرین" | "تمرين" | "tamreen" if args.len() == 0 => return repl::run(),
        "خدمتګار" | "khidmatgar" if args.len() == 0 => return server::run(),
        "کتابتون" | "kitabtoon" => {
            let query = args.next().unwrap_or_default().to_lowercase();
            if args.next().is_some() {
                return Err(io::Error::other(HELP));
            }
            let mut found = false;
            let mut out = io::stdout().lock();
            for e in jaba_catalog::ENTRIES {
                let row = e.signature();
                if row.to_lowercase().contains(&query) {
                    if let Err(e) = writeln!(out, "{row}") {
                        if e.kind() == io::ErrorKind::BrokenPipe {
                            return Ok(0);
                        }
                        return Err(e);
                    }
                    found = true
                }
            }
            return Ok(i32::from(!found));
        }
        "--version" => {
            println!("Jaba {DISTRIBUTION}");
            return Ok(0);
        }
        "جوړ" | "jor"
            if args.next().as_deref() == Some(if cmd == "jor" { "kra" } else { "کړه" }) =>
        {
            "build"
        }
        "پلټنه" | "palatana" => "debug",
        "وازمويه" | "wazmoya" => "test",
        "سينګار_کړه" | "singar_ka" => "fmt",
        "کره_کړه" | "kara_ka" => "lint",
        "سندونه" | "sanaduna" => "docs",
        "وچلوه" | "wachalawa" => "run",
        "وګوره" | "wagora" => "check",
        "وليکه" | "walika" => "input",
        _ => return Err(io::Error::other(HELP)),
    };
    if action == "build" && args.as_slice() == ["--session"] {
        return session::run();
    }
    let mut file = None;
    let mut mode = "normal".to_owned();
    let mut out = None;
    let mut opt = false;
    let mut check = false;
    let mut tests = tooling::TestOptions::default();
    let mut locked = false;
    let mut library = false;
    let mut forwarded = vec![];
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-o" if action == "build" && out.is_none() => {
                out = Some(PathBuf::from(
                    args.next().ok_or_else(|| io::Error::other(HELP))?,
                ))
            }
            "--" if matches!(action, "run" | "debug") => {
                forwarded.extend(args);
                break;
            }
            "--filter" if action == "test" && tests.filter.is_none() => {
                let value = args
                    .next()
                    .filter(|s| !s.is_empty() && !s.starts_with("--"))
                    .ok_or_else(|| io::Error::other(HELP))?;
                tests.filter = Some(value);
            }
            "--repeat" if action == "test" && tests.repeat.is_none() => {
                let count = args
                    .next()
                    .and_then(|n| n.parse::<usize>().ok())
                    .filter(|n| (1..=100).contains(n))
                    .ok_or_else(|| io::Error::other("--repeat 1..100"))?;
                tests.repeat = Some(count);
            }
            "--bench" if action == "test" && !tests.bench => tests.bench = true,
            "--check" if action == "fmt" => check = true,
            "--library" if action == "build" => library = true,
            "--release" => opt = true,
            "--locked" => locked = true,
            "--offline" => (),
            s if s.starts_with("--diagnostics=") => {
                mode = s[14..].to_owned();
                if !matches!(mode.as_str(), "normal" | "beginner" | "expert" | "machine") {
                    return Err(io::Error::other(HELP));
                }
            }
            s if !s.starts_with('-') && s.ends_with(".jaba") && file.is_none() => file = Some(arg),
            _ => return Err(io::Error::other(HELP)),
        }
    }
    if matches!(action, "fmt" | "lint" | "docs") {
        return tooling::tools(action, file, check, &mode);
    }
    if action == "test" {
        if file.is_some() {
            return Err(io::Error::other(HELP));
        }
        return tooling::tests(locked, opt, &mode, tests);
    }
    let project = if action != "input" && file.is_none() {
        Some(jaba_project::Project::open(std::path::Path::new("."))?)
    } else {
        None
    };
    let path = if let Some(project) = &project {
        project
            .entry
            .to_str()
            .ok_or_else(|| io::Error::other("UTF-8"))?
            .to_owned()
    } else {
        file.ok_or_else(|| io::Error::other(HELP))?
    };
    if action == "input" {
        return jaba_input::session(path.as_ref()).map(|_| 0);
    }
    let mut sources = jaba_project::Sources::default();
    let ast = if let Some(project) = &project {
        let deps = project.packages(locked)?;
        let result = project.parse(&mut sources, &deps);
        for w in std::mem::take(&mut sources.warnings) {
            eprintln!("{}", sources.render(w, &mode))
        }
        result
    } else {
        let mut bytes = vec![];
        fs::File::open(&path)?
            .take(4194305)
            .read_to_end(&mut bytes)?;
        if bytes.len() > 4194304 {
            return Err(io::Error::other("فايل د 4 MiB نه لوے دے"));
        }
        let src = match std::str::from_utf8(&bytes) {
            Ok(s) => s,
            Err(e) => {
                let s = std::str::from_utf8(&bytes[..e.valid_up_to()]).unwrap();
                eprintln!("{}", err(s.len(), 1, "ناسم UTF-8").render(&path, s, &mode));
                return Ok(1);
            }
        };

        sources.files.push((0, path.clone(), src.to_owned()));
        jaba_source::scan(src).and_then(|(tokens, w)| {
            for d in w {
                eprintln!("{}", d.render(&path, src, &mode))
            }
            jaba_syntax::parse(tokens)
        })
    };
    let report = |mut ds: Vec<Error>| {
        ds.sort_by_key(|e| e.p);
        if ds.len() > 20 && !ds[0].warning {
            ds.truncate(20);
            ds.push(err(0, 12, "نورې غلطۍ هم شته"))
        }
        for d in ds {
            eprintln!("{}", sources.render(d, &mode))
        }
    };

    let ast = match ast {
        Ok(ast) => ast,
        Err(e) => {
            report(e);
            return Ok(1);
        }
    };
    let program = match jaba_check::check_all(&ast) {
        Ok(ir) => ir,
        Err(e) => {
            report(e);
            return Ok(1);
        }
    };
    if action == "check" {
        return Ok(0);
    }
    if !library && program.entry.is_none() {
        report(vec![err(0, 2012, "شروع يا يوه چلېدونکې کرښه وليکه")]);
        return Ok(1);
    }
    // Native faults include the source path. Preserve editor and debugger
    // locations, but don't embed the checkout root in a release executable.
    if let Some(project) = project.as_ref().filter(|_| opt && action == "build") {
        for (_, path, _) in &mut sources.files {
            let file = std::path::Path::new(path.as_str());
            if let Ok(relative) = file.strip_prefix(&project.root) {
                *path = relative.display().to_string();
            }
        }
    }
    let files: Vec<_> = sources
        .files
        .iter()
        .map(|(base, path, text)| (*base, path.as_str(), text.as_str()))
        .collect();
    if library {
        let dst = out.unwrap_or_else(|| PathBuf::from("jaba-lib"));
        jaba_codegen::build_library(&program, &files, &dst, opt)?;
        return Ok(0);
    }
    if action == "debug" {
        let source = jaba_codegen::executable_source(&program, &files, true)?;
        return jaba_codegen::run(&source, opt, &forwarded);
    }
    let c = jaba_codegen::emit_files(&program, &files)?;
    if action == "run" {
        return jaba_codegen::run(&c, opt, &forwarded);
    }
    let dst = out
        .or_else(|| project.as_ref().map(|p| p.output()))
        .unwrap_or_else(|| PathBuf::from(&path).with_extension(""));
    if dst.extension().is_some_and(|x| x == "jaba") {
        return Err(io::Error::other("بل نوم ورکړه"));
    }
    jaba_codegen::build(&c, &dst, opt)?;
    Ok(0)
}
