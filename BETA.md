# ژبه · Jaba 0.12.0-beta.2

This is a public test build of the Pakistani Pashto programming language. Use it on a trusted development machine with disposable data. These packages are unsigned. The independent safety review, participant study, compatibility freeze and production support decisions remain open. The previous v0.6.0 release stays available separately.

## Choose your kit

Once published, the [GitHub prereleases](https://github.com/hassanraza-ai/jaba/releases) list the packages and SHA256SUMS. Match the version to this guide. Compare the SHA-256 of the file you downloaded with its entry before installing. On Linux use `sha256sum FILE`, on macOS use `shasum -a 256 FILE`, and in PowerShell use `Get-FileHash -Algorithm SHA256 FILE`. A digest detects corruption. It does not authenticate the publisher.

| Host | What to install | Where to find Jaba |
| --- | --- | --- |
| Ubuntu 24.04 x86-64 | Install Clang 18 and build-essential. Extract the tar.gz into a new directory, or install the .deb with apt. | Extracted folder, or `/opt/jaba-0.12.0-beta.2-linux-x86_64` |
| Windows x64 | Install Clang and the Visual Studio C++ build tools with Windows SDK. Extract the ZIP or choose setup for yourself or all users. | Extracted folder, or `kit` under the directory chosen during setup |
| Intel Mac | Install Xcode Command Line Tools and use the x86_64 package. | `/opt/jaba-0.12.0-beta.2-macos-x86_64` |
| Apple Silicon Mac | Install Xcode Command Line Tools and use the aarch64 package. | `/opt/jaba-0.12.0-beta.2-macos-aarch64` |

Use Python 3.11 or later for diagnostic scripts. Respect your system's security policy. If unsigned software is blocked, use browser practice or build from source.

## First run

Installed a system package or used Windows Setup? Open a **new terminal** in a writable folder. On Ubuntu, apt installs the required build tools with the local Debian package. On macOS start a new login shell. Windows Setup offers a personal or machine-wide installation.

```sh
jaba --version
jaba halat --native
jaba naway salam
cd salam
jaba wachalawa
```

Expect `Jaba 0.12.0-beta.2` and **سلام دنيا**. If a different compiler responds, use `where.exe jaba` on Windows or `type -a jaba` in Bash or Zsh to check which copy comes first. The new compiler also supports `jaba حالت --show-paths` for local troubleshooting. Keep private paths out of public reports.

For a portable archive or to check a specific installation, open the kit directory. In PowerShell use `.\bin\jaba.exe` in place of `./bin/jaba`.

```sh
./bin/jaba --version
./bin/jaba wachalawa examples/score.jaba
```

Expect `Jaba 0.12.0-beta.2` and `حسن — 18`. Keep the whole kit together. Open `guide/index.html` offline and copy `examples/shop` or `examples/roster` to a writable folder. Inspect `jaba-kit.json` for the exact source revision, host and per-file digests. See [Apache 2.0](LICENSE) and [licensing for linked programs](LICENSING.md). Third-party notices are in `notices/`.

## Set up an editor

Run `jaba editor` to check for editor launchers. See the [editor guide](https://github.com/hassanraza-ai/jaba/tree/main/editors) before changing any settings. The command line works independently of every editor. The optional graphical manager in `scripts/jaba_manager.py` needs Python 3.11 or newer with Tk. These six packages do not include the separate frozen desktop app.

## Source and compatibility

From the beta tag with Rust 1.88.0 and the host prerequisites, run

```sh
cargo fetch --locked
cargo build --release --workspace --locked --offline --features jaba/public-beta
```

The compiler and language server identify the beta. The project manifest compatibility value stays at `0.6.0`. Keep existing lock files, back up projects and data, and rebuild programs from source with a matching compiler and runtime. The older compiler cannot read every new language feature.

## Return to the previous release

Save work outside the kit. Before upgrading from [beta 1](https://github.com/hassanraza-ai/jaba/releases/tag/v0.12.0-beta.1), back up your projects and retain the matching installer and checksum. The Debian package uses the same name for both betas. Remove the installed beta before reinstalling an older package. Windows and macOS use versioned directories. Check the active compiler before removing a previous version.

Keep your old kit and projects separate. Remove the beta bin directory from PATH, restore the earlier path and confirm `jaba --version`. For portable copies remove only your extracted beta folder after saving your work. For Debian remove `jaba-beta-kit` with apt. For Windows setup use its uninstaller. For macOS have the administrator verify the receipt and installation path against `jaba-kit.json` before removing only this beta’s directory and its matching entry under `/etc/paths.d`. The receipt uses `io.github.hassanraza-ai.jaba.dev.<revision>` with the first 12 characters of the source revision. Forget the matching receipt only after removing the files. Restore a backup if your program changed data.

When reporting a problem, include the revision, OS, smallest example, expected output and actual diagnostic. Remove secrets and personal records. Never post sensitive security details publicly.
