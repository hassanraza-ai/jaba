# عامه بېټا · Try Jaba 0.12.0-beta.2

<p dir="rtl" lang="ps">دا د ازموينې نسخه ده. خپل پخواني فايلونه بېل وساتئ. اول د نمرو مثال وچلوئ او بيا خپل پروګرام وليکئ.</p>

Beta 2 adds system command registration, native health checks, reversible editor setup and the optional graphical manager. Try arrays of records, tuples, dictionaries, sets, callbacks, more precise diagnostics, the class register and the shop. This beta also includes the [native compiler optimizations](performance.md). It is an unsigned testing release. Keep your previous installation and backups. Independent safety and participant review remain open.

## Run the browser edition

Open **Practice** in the online guide. The 15 exercises include scores, borrowing and modules. Open **سبقونه** for a separate 13-lesson workbook with starter and solution downloads. **کتابتون** lists the library operations available directly, using temporary browser data, or on native hosts.

Use **Projects** to save a draft on this device. Export a ZIP before clearing storage or switching devices. The offline control downloads the practice files after a successful online visit. Wait for confirmation before disconnecting. Browser storage can be evicted. A native compiler is still needed for packages, SQLite, system APIs, concurrency and foreign libraries.

## Choose a native package

Use the beta release page and compare your download against **SHA256SUMS** before opening it. Check the CPU architecture as well as the operating system. The packages have no code signature or notarization. Follow your organization's security policy. If an installer is blocked, use the browser or [build from source](development.md).

| Host | Requirements and package |
| --- | --- |
| Ubuntu 24.04 x86-64 | Clang 18 and build-essential. Unpack the tar.gz into a new folder or install the local .deb with apt. |
| Windows x64 | Clang, Visual Studio C++ tools and Windows SDK. Extract the ZIP or choose setup for yourself or all users. Try an x64 developer shell if your SDK is not found. |
| macOS Intel | Xcode Command Line Tools and the macos-x86_64 package. |
| macOS Apple Silicon | Xcode Command Line Tools and the macos-aarch64 package. |

Open the extracted folder. For Windows setup open its `kit` directory. The Ubuntu and macOS system packages install in `/opt/jaba-0.12.0-beta.2-HOST`, with HOST matching the platform in the filename. Use Python 3.11 or later for the optional diagnostic scripts.

## From installation to سلام دنيا

On Ubuntu use `sudo apt install ./jaba-0.12.0-beta.2-linux-x86_64.deb` in the download directory and review the dependencies. After installation on Windows, Ubuntu or macOS, open a fresh terminal in a writable directory. On a Mac use a new login shell.

```sh
jaba --version
jaba halat --native
jaba naway salam
cd salam
jaba wachalawa
```

Look for **سلام دنيا**. Use `jaba حالت --native` for the same health check in Pashto script. Try `jaba editor` to discover your editors. See [editor setup](development.md#connect-an-editor) for a reversible connection. The optional manager script needs Python 3.11+ with Tk. No Python is needed for the native terminal commands.

## Check the version and score

```sh
./bin/jaba --version
./bin/jaba wachalawa examples/score.jaba
```

In PowerShell use `.\bin\jaba.exe`. Expect `Jaba 0.12.0-beta.2` and `حسن — 18`. Keep the `bin` and `lib` folders together. The kit manifest records the revision and file digests. The `0.6.0` compatibility field in projects is intentional. Do not rewrite it to the beta label.

Copy `examples/shop` to a writable directory. Follow its README to enter sales and check the closing stock. For a larger project try `examples/roster`. See the [project guide](status.md#pick-a-project) for the differences between editions.

## Go back safely

Keep your previous beta installer, checksums and project backup. Use separate folders for each version. Save your work before removing a portable copy or using the Windows uninstaller. On Ubuntu the beta package name is `jaba-beta-kit`. Remove the current Debian package before reinstalling an older one. On macOS verify the receipt `io.github.hassanraza-ai.jaba.dev.<revision>` with `pkgutil --pkg-info`. Replace the revision with the first 12 characters of the source hash from `jaba-kit.json`. Have the administrator save user files, remove only the matching versioned directory under `/opt` and the matching filename under `/etc/paths.d`, then forget that receipt with `sudo pkgutil --forget` followed by its identifier. Return to the earlier PATH, confirm `jaba --version` and restore copies of your original projects and data. Rebuild executables with the compiler and runtime from the same kit.
