//! Report editor availability without launching clients. Only dedicated,
//! known configuration files are eligible for an explicit connection.
use serde_json::json;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const USAGE: &str =
    "jaba editor [--json | --inspect CLIENT ABSOLUTE_PATH | CLIENT [--connect | --disconnect]]";
const CLIENTS: &[(&str, &str, &str)] = &[
    (
        "vscode",
        "code",
        "Install the private VSIX in a trusted profile.",
    ),
    (
        "vscodium",
        "codium",
        "Install the private VSIX in a trusted profile.",
    ),
    (
        "neovim",
        "nvim",
        "Neovim 0.11 or newer. Open only trusted projects.",
    ),
    ("helix", "hx", "Check with hx --health jaba."),
    ("vim", "vim", "Enable filetype plugin on and syntax on."),
    ("emacs", "emacs", "Use jaba-mode.el with Eglot."),
    (
        "sublime",
        "subl",
        "Add the Jaba syntax and configure the LSP package.",
    ),
    ("zed", "zed", "Use the Jaba development extension."),
    (
        "idea",
        "idea",
        "Use External Tools with wagora and wachalawa.",
    ),
    (
        "pycharm",
        "pycharm",
        "Use External Tools with wagora and wachalawa.",
    ),
];

fn present(name: &str) -> bool {
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|dir| dir.is_absolute())
        .any(|dir| {
            let suffixes: &[&str] = if cfg!(windows) {
                &[".exe", ".cmd", ".bat"]
            } else {
                &[""]
            };
            suffixes
                .iter()
                .any(|suffix| crate::health::executable(&dir.join(format!("{name}{suffix}"))))
        })
}

fn absolute(key: &str) -> Option<PathBuf> {
    env::var_os(key)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

// A menu entry is a hint, not a trusted executable. Never parse Exec lines,
// launch a client or run shell discovery commands to obtain this information.
fn desktop_entry(client: &str) -> bool {
    let (roots, names): (Vec<PathBuf>, &[&str]) = if cfg!(windows) {
        let roots = [
            absolute("LOCALAPPDATA").map(|p| p.join("Programs")),
            absolute("ProgramFiles"),
            absolute("ProgramFiles(x86)"),
        ];
        let names: &[&str] = match client {
            "vscode" => &["Microsoft VS Code/Code.exe"],
            "vscodium" => &["VSCodium/VSCodium.exe"],
            "sublime" => &["Sublime Text/sublime_text.exe"],
            "zed" => &["Zed/Zed.exe"],
            "neovim" => &["Neovim/bin/nvim.exe"],
            _ => return false,
        };
        (roots.into_iter().flatten().collect(), names)
    } else if cfg!(target_os = "macos") {
        let mut roots = vec![PathBuf::from("/Applications")];
        if let Some(home) = absolute("HOME") {
            roots.push(home.join("Applications"));
        }
        let names: &[&str] = match client {
            "vscode" => &["Visual Studio Code.app/Contents/Info.plist"],
            "vscodium" => &["VSCodium.app/Contents/Info.plist"],
            "sublime" => &["Sublime Text.app/Contents/Info.plist"],
            "zed" => &["Zed.app/Contents/Info.plist"],
            "idea" => &[
                "IntelliJ IDEA.app/Contents/Info.plist",
                "IntelliJ IDEA CE.app/Contents/Info.plist",
            ],
            "pycharm" => &[
                "PyCharm.app/Contents/Info.plist",
                "PyCharm CE.app/Contents/Info.plist",
            ],
            "emacs" => &["Emacs.app/Contents/Info.plist"],
            "vim" => &["MacVim.app/Contents/Info.plist"],
            _ => return false,
        };
        (roots, names)
    } else {
        let mut roots = vec![
            PathBuf::from("/usr/share/applications"),
            PathBuf::from("/usr/local/share/applications"),
            PathBuf::from("/var/lib/flatpak/exports/share/applications"),
            PathBuf::from("/var/lib/snapd/desktop/applications"),
        ];
        if let Some(data) =
            absolute("XDG_DATA_HOME").or_else(|| absolute("HOME").map(|p| p.join(".local/share")))
        {
            roots.push(data.join("applications"));
            roots.push(data.join("flatpak/exports/share/applications"));
        }
        let names: &[&str] = match client {
            "vscode" => &[
                "code.desktop",
                "com.visualstudio.code.desktop",
                "code_code.desktop",
            ],
            "vscodium" => &["codium.desktop", "com.vscodium.codium.desktop"],
            "sublime" => &["sublime_text.desktop", "com.sublimetext.three.desktop"],
            "zed" => &["dev.zed.Zed.desktop", "zed.desktop"],
            "idea" => &["jetbrains-idea.desktop", "jetbrains-idea-ce.desktop"],
            "pycharm" => &["jetbrains-pycharm.desktop", "jetbrains-pycharm-ce.desktop"],
            "emacs" => &["emacs.desktop"],
            "vim" => &["gvim.desktop"],
            "neovim" => &["nvim.desktop"],
            "helix" => &["Helix.desktop", "helix.desktop"],
            _ => return false,
        };
        (roots, names)
    };
    roots
        .iter()
        .any(|root| names.iter().any(|name| root.join(name).is_file()))
}

fn config(client: &str) -> io::Result<PathBuf> {
    let dir = if client == "emacs" {
        let base = if cfg!(windows) {
            absolute("APPDATA")
        } else {
            absolute("HOME")
        };
        base.map(|p| p.join(".emacs.d/jaba"))
    } else if client == "sublime" {
        let base = if cfg!(windows) {
            absolute("APPDATA").map(|p| p.join("Sublime Text"))
        } else if cfg!(target_os = "macos") {
            absolute("HOME").map(|p| p.join("Library/Application Support/Sublime Text"))
        } else {
            absolute("XDG_CONFIG_HOME")
                .or_else(|| absolute("HOME").map(|p| p.join(".config")))
                .map(|p| p.join("sublime-text"))
        };
        base.map(|p| p.join("Packages/Jaba"))
    } else if cfg!(windows) {
        match client {
            "neovim" => absolute("LOCALAPPDATA").map(|p| p.join("nvim")),
            "helix" => absolute("APPDATA").map(|p| p.join("helix")),
            _ => absolute("USERPROFILE").map(|p| p.join("vimfiles")),
        }
    } else if client == "vim" {
        absolute("HOME").map(|p| p.join(".vim"))
    } else {
        absolute("XDG_CONFIG_HOME")
            .or_else(|| absolute("HOME").map(|p| p.join(".config")))
            .map(|p| p.join(if client == "neovim" { "nvim" } else { "helix" }))
    };
    dir.ok_or_else(|| io::Error::other("Set an absolute home or configuration directory."))
}

type File = (&'static str, &'static str);
fn files(client: &str) -> &'static [File] {
    match client {
        "emacs" => &[(
            "jaba-mode.el",
            include_str!("../../../editors/emacs/jaba-mode.el"),
        )],
        "sublime" => &[
            (
                "Jaba.sublime-syntax",
                include_str!("../../../editors/sublime/Jaba.sublime-syntax"),
            ),
            (
                "LSP.sublime-settings.example",
                include_str!("../../../editors/sublime/LSP.sublime-settings"),
            ),
        ],
        "neovim" => &[(
            "plugin/jaba.lua",
            include_str!("../../../editors/neovim/jaba.lua"),
        )],
        "helix" => &[(
            "languages.toml",
            include_str!("../../../editors/helix/languages.toml"),
        )],
        "vim" => &[
            (
                "pack/jaba/start/jaba/ftdetect/jaba.vim",
                include_str!("../../../editors/vim/ftdetect/jaba.vim"),
            ),
            (
                "pack/jaba/start/jaba/ftplugin/jaba.vim",
                include_str!("../../../editors/vim/ftplugin/jaba.vim"),
            ),
            (
                "pack/jaba/start/jaba/syntax/jaba.vim",
                include_str!("../../../editors/vim/syntax/jaba.vim"),
            ),
        ],
        _ => &[],
    }
}

fn verify(root: &Path, entries: &[File]) -> io::Result<()> {
    for (name, data) in entries {
        let path = root.join(name);
        if !path.symlink_metadata()?.is_file() || fs::read(&path)? != data.as_bytes() {
            return Err(io::Error::other(format!(
                "Personal changes preserved. Inspect {}",
                path.display()
            )));
        }
    }
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let dir = path.parent().ok_or_else(|| io::Error::other(USAGE))?;
    fs::create_dir_all(dir)?;
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(path)?;
    Ok(())
}

fn apply(client: &str, mode: &str) -> io::Result<()> {
    let entries = files(client);
    if entries.is_empty() {
        return Err(io::Error::other(
            "Use the client-specific instructions in editors/README.md.",
        ));
    }
    let root = config(client)?;
    if mode != "preview" && mode != "--disconnect" {
        if client == "emacs" {
            println!("M-x load-file → jaba-mode.el · M-x eglot");
        }
        if client == "sublime" {
            println!(
                "Syntax only. Review LSP.sublime-settings.example for language-server support."
            );
        }
    }
    let receipt = root.join(".jaba-editor-v1");
    for (name, _) in entries {
        let path = root.join(name);
        println!("{}", path.display());
        for parent in path
            .ancestors()
            .skip(1)
            .take_while(|p| p.starts_with(&root))
        {
            if parent.is_symlink() {
                return Err(io::Error::other(
                    "Choose a configuration directory without symlinks.",
                ));
            }
        }
    }
    if mode == "preview" {
        println!("jaba editor {client} --connect  /  jaba editor {client} --disconnect");
        return Ok(());
    }
    if receipt.symlink_metadata().is_ok() {
        if !receipt.symlink_metadata()?.is_file() || fs::read(&receipt)? != client.as_bytes() {
            return Err(io::Error::other(
                "Unexpected setup receipt. No changes made.",
            ));
        }
        verify(&root, entries)?;
        if mode == "--disconnect" {
            for (name, _) in entries {
                fs::remove_file(root.join(name))?;
            }
            fs::remove_file(receipt)?;
        }
        return Ok(());
    }
    if mode == "--disconnect" {
        return Err(io::Error::other(
            "No installation receipt. Existing settings preserved.",
        ));
    }
    if entries
        .iter()
        .any(|(n, _)| root.join(n).symlink_metadata().is_ok())
    {
        return Err(io::Error::other(
            "Existing settings preserved. Merge the example manually using editors/README.md.",
        ));
    }
    let mut written = Vec::new();
    let result = (|| -> io::Result<()> {
        for &(name, data) in entries {
            write_new(&root.join(name), data.as_bytes())?;
            written.push((name, data));
        }
        write_new(&receipt, client.as_bytes())
    })();
    if result.is_err() {
        for entry in written {
            if verify(&root, &[entry]).is_ok() {
                let _ = fs::remove_file(root.join(entry.0));
            }
        }
    }
    result
}

pub fn run(args: &[String]) -> io::Result<i32> {
    match args {
        [] | [_] if args.is_empty() || args[0] == "--json" => {
            let mut list = Vec::new();
            for &(id, cmd, help) in CLIENTS {
                let available = present(cmd);
                let desktop = desktop_entry(id);
                let connect = !files(id).is_empty();
                if args.is_empty() {
                    println!(
                        "{id}: {} · {help}",
                        if available {
                            "په PATH کښې شته"
                        } else if desktop {
                            "د اېډيټر نښه شته · Desktop entry only"
                        } else {
                            "په PATH کښې نشته"
                        }
                    );
                    if connect {
                        println!("  jaba editor {id}");
                    }
                }
                list.push(
                    json!({"id":id,"on_path":available,"desktop_entry":desktop,"connect":connect}),
                );
            }
            if !args.is_empty() {
                let tools = jaba_codegen::native_inputs()?;
                println!(
                    "{}",
                    json!({"schema":1,"editors":list,"toolchain":tools.selection,"driver":tools.name(),"driver_found":tools.driver.is_some(),"runtime":tools.runtime.is_some(),"revision":tools.revision,"issue":tools.issue})
                );
            }
        }
        [flag, client, path] if flag == "--inspect" => {
            let (_, _, help) = CLIENTS
                .iter()
                .find(|c| c.0 == client)
                .ok_or_else(|| io::Error::other(USAGE))?;
            let path = Path::new(path);
            if !path.is_absolute() || !crate::health::executable(path) {
                return Err(io::Error::other(
                    "Choose an existing absolute editor executable.",
                ));
            }
            println!(
                "{}",
                json!({"schema":1,"id":client,"executable":true,"help":help,"connect":!files(client).is_empty()})
            );
        }
        [client] if CLIENTS.iter().any(|c| c.0 == client) => {
            if files(client).is_empty() {
                if let Some(c) = CLIENTS.iter().find(|c| c.0 == client) {
                    println!("{}", c.2);
                }
            } else {
                apply(client, "preview")?;
            }
        }
        [client, mode] if matches!(mode.as_str(), "--connect" | "--disconnect") => {
            apply(client, mode)?
        }
        _ => return Err(io::Error::other(USAGE)),
    }
    Ok(0)
}
