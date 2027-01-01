//! Report editor availability without launching clients. Only dedicated,
//! known configuration files are eligible for an explicit connection.
use serde_json::json;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const USAGE: &str = "jaba editor [--json | CLIENT [--connect | --disconnect]]";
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

fn config(client: &str) -> io::Result<PathBuf> {
    let dir = if cfg!(windows) {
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
                let connect = !files(id).is_empty();
                if args.is_empty() {
                    println!(
                        "{id}: {} · {help}",
                        if available {
                            "په PATH کښې شته"
                        } else {
                            "په PATH کښې نشته"
                        }
                    );
                    if connect {
                        println!("  jaba editor {id}");
                    }
                }
                list.push(json!({"id":id,"on_path":available,"connect":connect}));
            }
            if !args.is_empty() {
                println!("{}", json!({"schema":1,"editors":list}));
            }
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
