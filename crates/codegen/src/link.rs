//! Select the host driver, archive and linker policy together. Never pass
//! user-supplied paths via a shell or a comma-separated linker option.
use super::*;
pub(super) const CC: &str = if cfg!(target_os = "linux") {
    "clang-18"
} else {
    "clang"
};
pub(super) const RUNTIME: &str = if cfg!(target_env = "msvc") {
    "jaba_runtime.lib"
} else {
    "libjaba_runtime.a"
};
pub(super) const LIB: &str = if cfg!(target_env = "msvc") {
    "jaba.dll"
} else if cfg!(target_os = "macos") {
    "libjaba.dylib"
} else {
    "libjaba.so"
};

pub(super) fn link(input: &Path, output: &Path, opt: bool, shared: bool) -> io::Result<()> {
    let inputs = native_inputs()?;
    let mut cc = inputs.command()?;
    cc.current_dir(input.parent().unwrap());
    cc.env_remove("CFLAGS")
        .env_remove("LDFLAGS")
        .args(["-std=c17", if opt { "-O2" } else { "-O0" }])
        .arg(std::path::absolute(input)?)
        .arg(inputs.runtime.as_ref().unwrap());
    if cfg!(target_env = "msvc") {
        cc.args([
            "-fms-runtime-lib=dll",
            "-Xlinker",
            "/NODEFAULTLIB:libcmt",
            "-Xlinker",
            "/NODEFAULTLIB:libucrt",
            "-Xlinker",
            "/NODEFAULTLIB:libvcruntime",
            "-Xlinker",
            "/OPT:REF",
            "-Xlinker",
            "/STACK:8388608",
        ]);
        for lib in [
            "msvcrt",
            "ucrt",
            "vcruntime",
            "advapi32",
            "bcrypt",
            "crypt32",
            "kernel32",
            "ntdll",
            "userenv",
            "ws2_32",
            "dbghelp",
            "ole32",
            "shell32",
            "synchronization",
            "secur32",
            "user32",
            "gdi32",
        ] {
            cc.args(["-Xlinker", &format!("/DEFAULTLIB:{lib}.lib")]);
        }
        if shared {
            let mut name = std::ffi::OsString::from("/IMPLIB:");
            name.push(std::path::absolute(output.with_extension("lib"))?);
            cc.args(["-shared", "-Xlinker"]).arg(name);
        }
    } else if cfg!(target_os = "macos") {
        cc.args([
            "-Wl,-dead_strip",
            "-liconv",
            "-framework",
            "Security",
            "-framework",
            "CoreFoundation",
            "-framework",
            "SystemConfiguration",
        ]);
        if shared {
            cc.args([
                "-fPIC",
                "-dynamiclib",
                "-Wl,-install_name,@rpath/libjaba.dylib",
            ]);
        }
    } else {
        cc.arg("-Wl,--gc-sections")
            .args(opt.then_some("-Wl,--strip-debug"));
        if shared {
            cc.args(["-fPIC", "-shared", "-Wl,-z,defs"]);
            if inputs.bundled() {
                // Zig rejects --exclude-libs. Keep runtime symbols private using
                // a fixed filename in the same fresh directory as library.c.
                fs::write(
                    input.with_file_name("exports.map"),
                    "{ global: jaba_v1_*; local: *; };\n",
                )?;
                cc.arg("-Wl,--version-script=exports.map");
            } else {
                cc.arg("-Wl,--exclude-libs,ALL");
            }
        }
        cc.args(["-ldl", "-lpthread", "-lm"]);
    }
    let res = cc
        .arg("-o")
        .arg(std::path::absolute(output)?)
        .output()
        .map_err(|e| io::Error::other(format!("{}: {e}", inputs.name())))?;
    if !res.status.success() {
        return Err(io::Error::other(format!(
            "{}{}",
            String::from_utf8_lossy(&res.stdout),
            String::from_utf8_lossy(&res.stderr)
        )));
    }
    Ok(())
}
