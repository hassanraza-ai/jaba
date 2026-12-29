use super::*;
use serde_json::json;
fn tag(t: Ty) -> Option<i64> {
    match t {
        UNIT => Some(0),
        INT => Some(1),
        BOOL => Some(2),
        TEXT => Some(4),
        DECIMAL => Some(8),
        v if v == INT << ELEMENT_SHIFT => Some(5),
        _ => None,
    }
}
/// Export only typed, public, top-level functions. Dynamic symbol names
/// contain compiler-controlled ASCII. Original spellings live in JSON.
pub fn build_library(
    pr: &Program,
    files: &[(usize, &str, &str)],
    out: &Path,
    opt: bool,
) -> io::Result<()> {
    if pr.exports.is_empty() {
        return Err(io::Error::other("J6302 ښکاره کار_وکړه وليکه"));
    }
    if out.symlink_metadata().is_ok() {
        return Err(io::Error::other("J6303 دې کتابتون ته نوې لاره ورکړه"));
    }
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let dir = tempfile::tempdir_in(parent)?;
    let bundle = dir.path().join("lib");
    fs::create_dir(&bundle)?;
    let mut header = include_str!("abi.h").to_owned();
    let mut rust = String::from(
        r#"#[repr(C)]
#[derive(Default)]
pub struct JabaValue {
    pub tag:i64,
    pub number:i64,
    pub data:*const std::ffi::c_void,
    pub len:usize,
}
#[link(name="jaba")]
unsafe extern "C" {
    pub fn jaba_v1_release(slot:*mut JabaValue);
"#,
    );
    let mut symbols = vec![];
    let mut native = translation_unit(pr, files)?;
    native.push_str("\n#include \"lib/jaba.h\"\n");
    native.push_str(include_str!("abi.c"));
    for f in &pr.exports {
        let invalid =
            || io::Error::other(format!("J6304 د «{}» قسم په دې کتابتون کښې نشته", f.name));
        let id = f.index;
        let inputs = pr.bodies[id]
            .params
            .iter()
            .map(|i| tag(pr.types[*i]).ok_or_else(invalid))
            .collect::<io::Result<Vec<_>>>()?;
        let result = tag(f.result).ok_or_else(invalid)?;
        let symbol = format!("jaba_v1_f{id}");
        let tags = inputs
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        writeln!(
            header,
            "int32_t {symbol}(const JabaValue *,size_t,JabaValue *);"
        )
        .unwrap();
        writeln!(
            rust,
            "    pub fn {symbol}(args:*const JabaValue,len:usize,out:*mut JabaValue)->i32;"
        )
        .unwrap();
        writeln!(native,"int32_t {symbol}(const JabaValue *a,size_t n,JabaValue *o){{static const int64_t t[]={{0,{tags}}};return jaba_call(f{id},t+1,{},a,n,o,{});}}",inputs.len(),f.wrapped).unwrap();
        symbols.push(json!({"name":f.name,"symbol":symbol,"params":inputs,"result":result,"wrapper":f.wrapped}))
    }
    header.push_str("#ifdef __cplusplus\n}\n#endif\n#endif\n");
    rust.push_str("}\n");
    fs::write(bundle.join("jaba.h"), header)?;
    fs::write(bundle.join("bindings.rs"), rust)?;
    fs::write(
        bundle.join("jaba.json"),
        serde_json::to_vec_pretty(&json!({"abi":1,"functions":symbols}))?,
    )?;
    fs::write(
        bundle.join("_jaba.py"),
        concat!(
            include_str!("../../runtime/src/values.py"),
            "\n",
            include_str!("package.py")
        ),
    )?;
    fs::write(
        bundle.join("__init__.py"),
        r#"from ._jaba import functions
__all__ = list(functions)

def __getattr__(name):
    if name in functions:
        return functions[name]
    raise AttributeError(name)
"#,
    )?;
    let src = dir.path().join("library.c");
    fs::write(&src, native)?;
    let output = Command::new("clang-18")
        .env_remove("CFLAGS")
        .env_remove("LDFLAGS")
        .args([
            "-std=c17",
            "-fPIC",
            "-shared",
            "-Wl,--exclude-libs,ALL",
            "-Wl,--gc-sections",
            "-Wl,-z,defs",
            if opt { "-O2" } else { "-O0" },
        ])
        .args(opt.then_some("-Wl,--strip-debug"))
        .arg(src)
        .arg(archive()?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(bundle.join("libjaba.so"))
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)));
    }
    fs::rename(bundle, out)
}
