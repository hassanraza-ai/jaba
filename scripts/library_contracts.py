"""Enrich the Rust declarations without a second hand-maintained list of names."""
from pathlib import Path
from library_cases import cases
from library_native import native

ROOT = Path(__file__).resolve().parents[1]
TYPES = {
    "Int": "پوره شمېره", "Decimal": "اعشاري شمېره", "Text": "ليک", "Bool": "هو_نه",
    "Ints": "لړۍ[پوره شمېره]", "Texts": "لړۍ[ليک]", "Decimals": "لړۍ[اعشاري شمېره]",
    "Dictionary": "قاموس[K، V]", "MapKey": "K", "MapValue": "V", "MapKeys": "لړۍ[K]",
    "SetOf": "ټولګه[T]", "Item": "T", "Items": "لړۍ[T]",
    "Unary": "کار (پوره شمېره) -> پوره شمېره", "Predicate": "کار (پوره شمېره) -> هو_نه",
    "Binary": "کار (پوره شمېره، پوره شمېره) -> پوره شمېره",
    "CompareFn": "کار (پوره شمېره، پوره شمېره) -> هو_نه",
}

# Select by operation for mixed-effect modules. The default is a pure computation.
EFFECTS = {
    "Bars Lines": "Reads fonts and writes a PNG to the supplied path",
    "Measure": "Reads system fonts",
    "ImageSize Pixel": "Reads a PNG file",
    "Crop Resize": "Reads and writes PNG files",
    "WavRead": "Reads a WAV file",
    "WavWrite": "Creates or replaces a WAV file",
    "Play": "Plays audio on an output device",
    "RecordSound": "Captures microphone samples",
    "Device": "Lists Linux PCM devices without opening a stream",
    "Form Events": "Opens a window and processes input",
    "Property Map Filter Partition TakeMap Fold SortBy": "Invokes the supplied synchronous callback",
    "TempDir": "Creates a temporary test directory",
    "EndTemp": "Removes a directory owned by the test runner",
    "Freeze Tick Restore": "Changes this thread’s test clock",
    "Event": "May write a filtered event to standard error",
    "Context": "Includes the caller’s source location",
    "Resolve": "Consults the host name resolver",
    "Tcp Udp HttpGet HttpPost WsText WsBinary": "Exchanges data with a remote peer",
    "Serve Routes": "Opens a bounded local HTTP listener",
    "TarList TarRead": "Reads an archive from disk",
    "SqlExec SqlBatch SqlMigrate": "May create or change a SQLite database",
    "SqlQuery": "Opens a database and reads rows",
    "FileRead FileSize FileList FileChunk": "Reads file data or metadata",
    "FileWrite": "Creates or truncates a file. Failure can leave partial data",
    "FileAppend": "Appends bytes. Failure can leave partial data",
    "FileReplace": "Stages a temporary file then replaces the destination",
    "FileTemp": "Creates a persistent temporary file. Caller removes it",
    "Directory": "Creates directories and missing parents",
    "FileWatch": "Polls metadata until a change or timeout",
    "FileRemove": "Deletes a file",
    "PathRoot": "Searches ancestors for a project manifest",
    "Platform": "Reads the current target name",
    "Env Args": "Reads process state",
    "Process": "Starts an executable and waits for output or timeout",
    "Exit": "Terminates the program for a valid exit status",
    "Prompt": "Writes a prompt and consumes one input line",
    "Stderr": "Writes to standard error",
    "Now Elapsed": "Reads a clock",
}
DEPENDENCIES = {
    "Bars Lines Measure": "cosmic-text and host fonts",
    "ImageSize Pixel Crop Resize": "tiny-skia",
    "WavRead WavWrite": "hound",
    "Play RecordSound": "Python 3, SDL2 and an audio device",
    "Device": "Linux /dev/snd",
    "Form Events": "GTK 3, PyGObject, Python 3 and a graphical display",
    "JsonGet JsonText JsonInt JsonPretty JsonArray JsonStream": "serde_json",
    "CsvRead CsvObjects CsvWrite": "csv and serde_json",
    "Compress Decompress": "flate2",
    "TarList TarRead": "tar and filesystem",
    "B64 Un64": "base64",
    "SqlExec SqlBatch SqlMigrate SqlQuery SqlVersion": "Bundled SQLite and rusqlite",
    "UrlJoin UrlAdd UrlRead": "url",
    "HttpGet HttpPost": "ureq and rustls",
    "Serve Routes": "httparse and loopback sockets",
    "WsText WsBinary": "tungstenite and sockets",
    "Tcp Udp Resolve": "Host networking",
    "Setting": "toml",
    "Normalize": "unicode-normalization",
    "Slice": "unicode-segmentation",
    "Match": "regex",
    "Date DateShift Instant": "chrono",
    "Zone": "chrono and chrono-tz",
    "ParseDecimal": "jaba-decimal",
    "BigAdd BigMultiply": "num-bigint",
    "FileTemp FileReplace TempDir EndTemp": "tempfile and filesystem",
    "Process": "Host executable and temporary storage",
}
OPTIONAL = set("Play RecordSound Form Events Device Bars Lines Measure".split())


def spelling(shape):
    for wrapper, name in [("Checked(&", "نتيجه"), ("Maybe(&", "امکان")]:
        if shape.startswith(wrapper) and shape.endswith(")"):
            return name + "[" + spelling(shape[len(wrapper):-1]) + "]"
    return TYPES[shape]


def lookup(table, op, default):
    matches = [value for keys, value in table.items() if op in keys.split()]
    if len(matches) > 1:
        raise ValueError(op)
    return matches[0] if matches else default


def enrich(entries):
    words = (ROOT / "crates/input/src/words.txt").read_text(encoding="utf-8").splitlines()
    hints = {word: key for key, word in (line.split() for line in words)}
    lines = (ROOT / "scripts/library_purpose.txt").read_text(encoding="utf-8").splitlines()
    purposes = dict(line.split(maxsplit=1) for line in lines)
    if len(lines) != len(purposes) or purposes.keys() != {e["operation"] for e in entries}:
        raise ValueError("Each catalog operation needs exactly one description")
    portable, host = cases(), native()
    if set(portable) & set(host) or set(portable) | set(host) != {e["operation"] for e in entries}:
        raise ValueError("Catalog operation missing or duplicated across fixture sets")
    for e in entries:
        op, mode, result = e["operation"], e["capability"], e["result"]
        name = e["module"] + "." + e["name"]
        args = "، ".join(map(spelling, e["arguments"]))
        if mode == "native":
            first, edge, suite = host[op]
            targets = ["Ubuntu x86-64"]
            e["note"] += ". Practice returns J6502 on execution. Export the ZIP and use installed Jaba."
            e["practicePs"] = "دا کار په تمرين کښې نه چلېږي. پروژه ښکته کړه او په کمپيوټر يې وچلوه."
        else:
            ((first, _), (edge, _)), _ = portable[op]
            targets = ["Ubuntu x86-64", "Windows x64", "macOS Intel", "macOS Apple Silicon",
                       "Practice" if mode == "shared" else "Practice with adaptations"]
            suite = "scripts/library_cases.py"
            if mode == "shared":
                e["note"] = "Shared implementation or equivalent result. Run here or in installed Jaba."
                e["practicePs"] = "دا کار دلته او په کمپيوټر دواړو کښې چلېږي."
            else:
                e["practicePs"] = "په تمرين کښې د دې کار طريقه بدله ده."
                if op.startswith("File"):
                    e["note"] = ("Practice uses a temporary file list. List '.' and write flat names only. "
                                 "Download changes before running again. Native Jaba uses disk.")
                elif op == "Prompt":
                    e["note"] = "No interactive terminal. Fill Input before Run. Native Jaba reads a terminal line."
                elif op == "Args":
                    e["note"] = "No command line in practice. The list is empty. Run locally to supply arguments."
                elif op == "Platform":
                    e["note"] = "Practice reports browser-wasm32. Run locally to obtain the native target."
                else:
                    raise ValueError("Missing practice guidance for " + op)
        if not (ROOT / suite).is_file():
            raise ValueError(suite)
        errors = []
        if "Checked" in result:
            errors.append("Match کامياب or غلطي")
        if "Maybe" in result:
            errors.append("Match شته or نشته")
        if op in "Map TakeMap Filter Fold SortBy Partition Property".split():
            errors.append("Callback faults propagate")
        e.update(signature=f"{name}({args}) -> {spelling(result)}",
                 purpose=purposes[op] + ".",
                 romanCall=hints[e["module"]] + "." + e["roman"],
                 ownership="Borrows inputs. Caller owns the returned value.",
                 errors=". ".join(errors) or "Direct value. No checked error branch.",
                 effects=lookup(EFFECTS, op, "No external effects"),
                 hosts=targets, dependencies=lookup(DEPENDENCIES, op, "Jaba runtime"),
                 status="optional provider" if op in OPTIONAL else "supported",
                 example=name+"("+first+")", boundary=name+"("+edge+")",
                 exampleLink=f"#case-{op}", fixture=suite)
