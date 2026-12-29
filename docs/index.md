# لومړے پروګرام · First program

<p dir="rtl" lang="ps">په ژبه کښې کمپيوټر ته په پښتو هدايت ورکوو. راځئ چې په پرده «سلام دنيا» وليکو.</p>

A program is a list of instructions. In this lesson you will write one line, check it and turn it into a program that runs by itself.

## Install the preview

Use Ubuntu 24.04 on an x86-64 computer. Install `clang-18` and `build-essential` before working offline. Checking and composing need no linker. The interactive terminal uses `stty` from coreutils.

If you have the candidate archive, compare its hash with the trusted review record. From the directory with the archive and checksum, run the following in a terminal.

```sh
sha256sum -c jaba-0.5.0-dev-linux-x86_64.tar.gz.sha256
mkdir -p "$HOME/.local/opt"
tar -xzf jaba-0.5.0-dev-linux-x86_64.tar.gz -C "$HOME/.local/opt"
export PATH="$HOME/.local/opt/jaba-0.5.0-dev-linux-x86_64/bin:$PATH"
jaba --version
```

You should see `Jaba 0.5.0-dev`. Keep the entire extracted directory together. For a source checkout, use the [build instructions](development.md). You can keep multiple versions in separate directories and return to an earlier one by restoring your old PATH.

## وليکه · Write

Create a new UTF-8 file called `salam.jaba`. Copy this one line with a plain editor, or use the [Latin keyboard walkthrough](input.md).

```jaba
وليکه("سلام دنيا")
```

The word `وليکه` means “write”. The parentheses contain what to display. Double quotes mark the beginning and end of text.

## وګوره · Check

```sh
jaba wagora salam.jaba
```

Silence means it passed. If the command prints `غلطي`, read the line and column next to the file name. Try the [worked correction](errors.md).

## جوړ کړه · Build

```sh
jaba jor kra salam.jaba
./salam
```

The first command creates a native executable. The second runs it. Look for this output.

```text
سلام دنيا
```

Replace the greeting with your own name. Run `jaba wachalawa salam.jaba` to build and run once in a temporary directory. Run the build command again to update `./salam`. [Next lesson — a classroom score](learn.md).

## Start a project in the development build

Run these commands in a directory where you have permission to create a new folder.

```sh
jaba naway salam
cd salam
jaba wagora
jaba jor kra --release
./salam
jaba wachalawa
```

Both ways of running the project should print `سلام دنيا`. The first command is also spelled `jaba نوی salam`. It creates a new folder and refuses to replace an existing one. Edit `src/main.jaba` in a plain text editor. Save it and use `jaba وګوره` to check again. You can still pass a file explicitly to check it on its own.

Open `jaba.toml` to see the package name, package version, minimum compiler version and entry path. To start with another file, change the entry to an existing file such as `src/demo.jaba`. Keep it inside `src`. J6004 points to a missing or invalid path. J6005 tells you when the project needs a newer compiler.
