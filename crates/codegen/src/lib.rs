//! C17 lowering and private build directory management.
use jaba_ir::{Inst::*, *};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};
mod bridge;
mod link;
mod session;
mod slots;
mod tools;
pub use bridge::build_library;
pub use session::BuildSession;
pub use tools::{DISTRIBUTION, NativeInputs, executable as is_executable, native_inputs};
fn bytes(v: &[u8]) -> String {
    let mut s = String::from("(const unsigned char[]){");
    for b in v {
        write!(s, "{b},").unwrap()
    }
    s.push_str("0}");
    s
}
fn op(
    x: &Op,
    slot: &impl Fn(Id) -> String,
    prelude: &mut String,
    literals: &HashMap<*const u8, usize>,
    ty: Ty,
    site: (&str, usize, usize),
) -> String {
    let r = slot;
    match x {
        Op::Literal(l) => match l {
            Lit::Unit => "ZERO".into(),
            Lit::Decimal(i64::MIN) => "(V){8,INT64_MIN}".into(),
            Lit::Decimal(n) => format!("(V){{8,{n}LL}}"),
            Lit::Int(i64::MIN) => "NUM(INT64_MIN)".into(),
            Lit::Int(n) => format!("NUM({n}LL)"),
            Lit::Bool(b) => format!("BOOL({})", *b as i32),
            Lit::Char(c) => format!("(V){{3,{}}}", *c as u32),
            Lit::Text(s) => format!("jb_text(t{},{})", literals[&s.as_ptr()], s.len()),
        },
        Op::Read(a, m) => {
            if *m && ty & OWNED != Ty::EMPTY {
                format!("move_out(&{})", r(*a))
            } else {
                format!("slot_copy({})", r(*a))
            }
        }
        Op::Unary("!", a) => format!("BOOL(!{}.n)", r(*a)),
        Op::Unary(_, a) => format!("numeric('-',(V){{{}.tag,0}},{})", r(*a), r(*a)),
        Op::Binary(o, a, b) => {
            let (a, b) = (r(*a), r(*b));
            match *o {
                "==" => format!("BOOL(jb_equal({a},{b}))"),
                "!=" => format!("BOOL(!jb_equal({a},{b}))"),
                "<" | ">" | "<=" | ">=" => format!("BOOL({a}.n{o}{b}.n)"),
                _ => format!("numeric('{}',{a},{b})", if *o == "**" { "^" } else { o }),
            }
        }
        Op::Index(a, i) => format!("jb_index({},{})", r(*a), r(*i)),
        Op::Builtin("sum", args) if ty == DECIMAL => format!("decimal_sum({})", r(args[0])),
        Op::Builtin("quality", args) => format!(
            "jb_quality((const char*){},{})",
            bytes(format!("{}:{}:{}", site.0, site.1, site.2).as_bytes()),
            args.iter().map(|&i| r(i)).collect::<Vec<_>>().join(",")
        ),
        Op::Builtin(f, args) => format!(
            "jb_{f}({})",
            args.iter().map(|&i| r(i)).collect::<Vec<_>>().join(",")
        ),
        Op::Array(v) | Op::Format(v) | Op::Record(_, v) => {
            for (j, &i) in v.iter().enumerate() {
                writeln!(prelude, "scratch[{j}]={};", r(i)).unwrap();
            }
            if let Op::Record(tag, _) = x {
                return format!("jb_record(scratch,{},{tag})", v.len());
            }
            format!(
                "jb_list(scratch,{},{})",
                v.len(),
                matches!(x, Op::Format(_)) as i32
            )
        }
        Op::Apply(k, args, Some((env, n))) => format!(
            "jb_apply_bound(f{k},{},{},{},{},{n})",
            r(args[0]),
            r(args[1]),
            r(args[2]),
            r(*env)
        ),
        Op::Apply(k, args, None) => format!(
            "jb_apply(f{k},{},{},{})",
            r(args[0]),
            r(args[1]),
            r(args[2])
        ),
        Op::Foreign(f, args) => {
            for (j, &id) in args.iter().enumerate() {
                writeln!(prelude, "scratch[{j}]={};", r(id)).unwrap()
            }
            format!(
                "jb_foreign((const char*){},{},(const char*){},(const char*){},(const char*){},scratch,{},{})",
                bytes(f.python.as_deref().unwrap_or_default().as_bytes()),
                f.timeout_ms,
                bytes(f.path.as_bytes()),
                bytes(format!("{}:{}:{} {}", site.0, site.1, site.2, f.alias).as_bytes()),
                bytes(f.symbol.as_bytes()),
                args.len(),
                f.result.native_tag().unwrap()
            )
        }
        Op::Call(i, args) | Op::Spawn(i, args) => {
            for (j, arg) in args.iter().enumerate() {
                writeln!(
                    prelude,
                    "scratch[{j}]={};",
                    arg.map_or("(V){-1,0}".to_string(), r)
                )
                .unwrap();
            }
            if matches!(x, Op::Spawn(..)) {
                format!(
                    "jb_spawn(&group,f{i},task_run,swap_context,scratch,{})",
                    args.len()
                )
            } else {
                format!("f{i}(scratch)")
            }
        }
    }
}
pub fn emit(pr: &Program, src: &str, path: &str) -> io::Result<String> {
    emit_files(pr, &[(0, path, src)])
}
/// Offsets in the IR are global. Reset row and column at each file boundary.
pub fn emit_files(pr: &Program, files: &[(usize, &str, &str)]) -> io::Result<String> {
    executable_source(pr, files, false)
}
pub fn executable_source(
    pr: &Program,
    files: &[(usize, &str, &str)],
    debug: bool,
) -> io::Result<String> {
    let entry = pr
        .entry
        .ok_or_else(|| io::Error::other("شروع يا يوه چلېدونکې کرښه وليکه"))?;
    let mut s = translation_unit(pr, files, debug)?;
    writeln!(s,"int main(void){{V result=f{entry}(NULL);if(result.tag==6)(void)jb_live();if(result.tag==6 && result.n>=1000 && result.n<=1255)return (int)result.n-1000;if(result.tag==6){{fprintf(stderr,\"%s:%d:%d J500%d غلطي — %s\\n\",fault_file ? fault_file : file0,fault_line,fault_col,(int)result.n,message(result.n));show_trace();return 3;}}jb_drop(result);return jb_live()?4:0;}}").unwrap();
    Ok(s)
}
fn translation_unit(
    pr: &Program,
    files: &[(usize, &str, &str)],
    debug: bool,
) -> io::Result<String> {
    pr.verify().map_err(|e| io::Error::other(e.msg))?;
    let optimize = !debug && std::env::var_os("JABA_NO_SLOT_OPT").is_none();
    let mut s = String::new();
    if optimize {
        s.push_str("#define JB_FAST_SLOTS 1\n");
    }
    s.push_str(include_str!("runtime.h"));
    let mut positions: HashMap<_, _> = pr
        .bodies
        .iter()
        .flat_map(|b| &b.code)
        .filter_map(|(p, inst)| matches!(inst, Set(..)).then_some((*p, (1, 1, 0))))
        .collect();
    if debug {
        s.push_str("typedef struct {size_t index;const unsigned char *name;} Local;\nextern int32_t jb_debug(const unsigned char*,size_t,const V*,const Local*,size_t,size_t);\n");
        for b in &pr.bodies {
            for &(_, p) in &b.statements {
                positions.insert(p, (1, 1, 0));
            }
        }
    }
    if files.is_empty() {
        return Err(io::Error::other("فايل نشته"));
    }
    for (id, &(base, path, src)) in files.iter().enumerate() {
        writeln!(
            s,
            "static const unsigned char file{id}[]={};",
            bytes(path.as_bytes()).trim_start_matches("(const unsigned char[])")
        )
        .unwrap();
        let (mut line, mut col) = (1, 1);
        for (p, c) in src.char_indices().chain([(src.len(), '\0')]) {
            if let Some(v) = positions.get_mut(&(p + base)) {
                *v = (line, col, id)
            }
            if c == '\n' {
                line += 1;
                col = 1
            } else if c != '\u{feff}' {
                col += 1
            }
        }
    }
    // Each Arc lives through emission. Repeated references to a text
    // constant share a single read-only byte array in the translation unit.
    let mut literals = HashMap::new();
    for (_, inst) in pr.bodies.iter().flat_map(|b| &b.code) {
        if let Set(_, Op::Literal(Lit::Text(text))) = inst {
            let id = literals.len();
            literals.entry(text.as_ptr()).or_insert_with(|| {
                writeln!(
                    s,
                    "static const unsigned char t{id}[] = {};",
                    bytes(text.as_bytes()).trim_start_matches("(const unsigned char[])")
                )
                .unwrap();
                id
            });
        }
    }
    for i in 0..pr.bodies.len() {
        writeln!(s, "static V f{i}(V *args);").unwrap()
    }
    let concurrent = pr.bodies.iter().any(|body| {
        body.code
            .iter()
            .any(|(_, inst)| matches!(inst, Set(_, Op::Spawn(..))))
    });
    for (i, b) in pr.bodies.iter().enumerate() {
        // A REPL snapshot may intentionally inspect a cleared slot.
        let snapshot = b
            .code
            .iter()
            .any(|(_, inst)| matches!(inst, Set(_, Op::Builtin("snapshot", _))));
        let parent = b
            .code
            .iter()
            .any(|(_, inst)| matches!(inst, Set(_, Op::Spawn(..))));
        let scalar = |id: Id| {
            if optimize {
                slots::scalar_tag(pr.types[id])
            } else {
                None
            }
        };
        // Stable partition preserves reverse drop order among possible owners.
        // Keep the debugger's original indices when optimization is disabled.
        let (mut frame, scalars): (Vec<_>, Vec<_>) =
            b.regs.iter().copied().partition(|&id| scalar(id).is_none());
        let cleanup_len = frame.len();
        frame.extend(scalars);
        let slots: HashMap<_, _> = frame.into_iter().enumerate().map(|(i, r)| (r, i)).collect();
        let r = |id| format!("r[{}]", slots[&id]);
        let n = slots.len().max(1);
        // Keep aggregate argument storage on the heap even at -O0.
        let extra = b
            .code
            .iter()
            .map(|(_, inst)| match inst {
                Set(_, Op::Array(v) | Op::Format(v) | Op::Record(_, v)) => v.len(),
                Set(_, Op::Call(_, v) | Op::Spawn(_, v)) => v.len(),
                Set(_, Op::Foreign(_, v)) => v.len(),
                _ => 0,
            })
            .max()
            .unwrap_or(0)
            .max(1);
        let total = n + extra;
        writeln!(s,"static V f{i}(V *args){{\nif(depth>=512)return FAIL(8);\nV *r=calloc({total},sizeof(V));if(!r)return FAIL(7);V *scratch=r+{n};\n++depth;\nV out=ZERO;").unwrap();
        if parent {
            s.push_str("V group=ZERO;\n")
        }
        let mut seen = std::collections::HashSet::new();
        for (idx, &a) in b.params.iter().enumerate() {
            let v = r(a);
            if let Some(tag) = scalar(a) {
                // The caller owns the arguments. Validate before copying, leaving
                // omitted parameters zeroed until the default is evaluated.
                writeln!(s,"if(args[{idx}].tag>=0){{if(args[{idx}].tag!={tag}){{out=FAIL(9);goto cleanup;}}{v}=args[{idx}];}}").unwrap()
            } else {
                writeln!(s, "if(args[{idx}].tag>=0){v}=slot_copy(args[{idx}]);").unwrap()
            }
        }
        let mut points = b.statements.iter().peekable();
        if debug {
            // Put names in static storage even when debugging recursive calls.
            for (id, name) in &b.locals {
                writeln!(
                    s,
                    "static const unsigned char name{id}[]={};",
                    bytes(name.as_bytes()).trim_start_matches("(const unsigned char[])")
                )
                .unwrap();
            }
            s.push_str("static const Local vars[]={{0,NULL},");
            for (id, _) in &b.locals {
                writeln!(s, "{{{},name{id}}},", slots[id]).unwrap();
            }
            s.push_str("};\n");
        }
        let forward = if optimize {
            slots::forward(b, &pr.types)
        } else {
            HashMap::new()
        };
        for (pc, (p, inst)) in b.code.iter().enumerate() {
            if forward.contains_key(&(pc + 1)) {
                continue;
            }
            if debug {
                while let Some(&(_, at)) = points.next_if(|&&(i, _)| i == pc) {
                    let (line, _, file) = positions[&at];
                    writeln!(s,"if(jb_debug(file{file},{line},r,vars+1,{},depth)){{out=FAIL(1000);goto cleanup;}}",b.locals.len()).unwrap()
                }
            }
            let st = match inst {
                Set(dst, x) => {
                    // A borrowed read can transfer this frame's handle when
                    // the very next instruction returns the copy or clears
                    // its source. No intervening label, probe or other use.
                    let moved;
                    let x = if optimize
                        && let Op::Read(src, false) = x
                        && src != dst
                        && pr.types[*src] & OWNED != Ty::EMPTY
                        && b.code.get(pc + 1).is_some_and(|(_, next)| {
                            matches!(next,Return(r) if r == dst)
                                || matches!(next, Drop(r) if r == src)
                        }) {
                        moved = Op::Read(*src, true);
                        &moved
                    } else {
                        x
                    };
                    let v = r(*dst);
                    let direct = forward.get(&pc);
                    let operand = |id| match direct {
                        Some(&(tmp, src)) if tmp == id => r(src),
                        _ => r(id),
                    };
                    let (l, c, file) = positions.get(p).copied().unwrap_or((1, 1, 0));
                    let tag = scalar(*dst);
                    let direct = tag.and_then(|_| slots::scalar_op(x, &pr.types, &operand));
                    let direct = direct.or_else(|| {
                        if optimize && let Some((root, item)) = slots::append_move(b, pc, &pr.types)
                        {
                            Some(format!("append_move(&{},{})", r(root), r(item)))
                        } else {
                            None
                        }
                    });
                    let value = direct.unwrap_or_else(|| {
                        op(
                            x,
                            &operand,
                            &mut s,
                            &literals,
                            pr.types[*dst],
                            (files[file].1, l, c),
                        )
                    });
                    match (tag, x) {
                        // Verification proves the literal type and same-type reads.
                        (Some(_), Op::Read(..) | Op::Literal(_)) => format!("{v}={value};"),
                        // A producer can fail. Release unexpected handles here
                        // because the cleanup scan excludes scalar slots.
                        (Some(tag), _) => format!(
                            "{v}={value}; if({v}.tag!={tag}){{note_fault(file{file},{l},{c});out={v}.tag==6?{v}:FAIL(9);slot_drop({v});goto cleanup;}}"
                        ),
                        (None, _) => format!(
                            "replace(&{v},{value}); if({v}.tag==6){{note_fault(file{file},{l},{c});out={v};goto cleanup;}}"
                        ),
                    }
                }
                Loan { .. } | Through(_) => continue,
                Drop(a) if scalar(*a).is_some() => {
                    if !snapshot {
                        continue;
                    }
                    format!("{}=ZERO;", r(*a))
                }
                Drop(a) => format!("replace(&{},ZERO);", r(*a)),
                Label(l) => {
                    seen.insert(*l);
                    format!("L{l}: ;")
                }
                Jump(l) if concurrent && seen.contains(l) => {
                    format!("if(jb_point()){{out=FAIL(11);goto cleanup;}}goto L{l};")
                }
                Jump(l) => format!("goto L{l};"),
                False(a, l) => format!("if(!{}.n)goto L{l};", r(*a)),
                Supplied(a, l) => format!("if(args[{a}].tag>=0)goto L{l};"),
                Trap => "out=FAIL(9);goto cleanup;".into(),
                Return(a) => format!("out=move_out(&{});goto cleanup;", r(*a)),
            };
            writeln!(s, "{st}").unwrap()
        }
        writeln!(
            s,
            "cleanup: for(size_t i={cleanup_len};i>0;i--)slot_drop(r[i-1]);free(r);{}--depth;return out;}}",
            if parent { "jb_group_end(group);" } else { "" }
        )
        .unwrap()
    }
    Ok(s)
}
/// SHA-256 of a local build component, used to check the kit inventory.
pub fn digest(p: &Path) -> io::Result<String> {
    use std::io::Read;
    let mut file = fs::File::open(p)?;
    let mut sha = Sha256::new();
    let mut buf = [0; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Ok(format!("{:x}", sha.finalize()))
}
fn executable(out: &Path) -> PathBuf {
    if cfg!(windows)
        && !out
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("exe"))
    {
        let mut path = out.as_os_str().to_owned();
        path.push(".exe");
        return PathBuf::from(path);
    }
    out.to_owned()
}
pub fn build(source: &str, out: &Path, opt: bool) -> io::Result<()> {
    let out = executable(out);
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    let path = parent.join(
        out.file_name()
            .ok_or_else(|| io::Error::other("ناسم نوم"))?,
    );
    let meta = parent.join(format!(
        ".{}.jaba-build",
        path.file_name().unwrap().to_string_lossy()
    ));
    let owned = match path.symlink_metadata() {
        Ok(m) => {
            m.is_file()
                && meta.symlink_metadata().is_ok_and(|m| m.is_file())
                && fs::read_to_string(&meta)? == digest(&path)?
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(e),
    };
    if !owned && (path.symlink_metadata().is_ok() || meta.symlink_metadata().is_ok()) {
        return Err(io::Error::other("فايل شته — بل نوم د -o سره ورکړه"));
    }
    let dir = tempfile::Builder::new()
        .prefix(".jaba-")
        .tempdir_in(&parent)?;
    let input = dir.path().join("native.c");
    let output = dir.path().join(executable(Path::new("app")));
    fs::write(&input, source)?;
    link::link(&input, &output, opt, false)?;
    let stamp = dir.path().join("stamp");
    fs::write(&stamp, digest(&output)?)?;
    if owned {
        fs::rename(output, path)?;
        fs::rename(stamp, meta)?
    } else {
        fs::hard_link(&stamp, &meta)?;
        if let Err(e) = fs::hard_link(&output, path) {
            let _ = fs::remove_file(meta);
            return Err(e);
        }
    }
    Ok(())
}
pub fn run(source: &str, opt: bool, args: &[String]) -> io::Result<i32> {
    let dir = tempfile::tempdir()?;
    let out = dir.path().join("prog");
    build(source, &out, opt)?;
    Ok(Command::new(executable(&out))
        .args(args)
        .status()?
        .code()
        .unwrap_or(3))
}
