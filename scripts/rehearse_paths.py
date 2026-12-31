"""Replay the private Ubuntu build with recorded Rust source paths."""

import argparse
import json
import os
from pathlib import Path
import shlex
import subprocess
from tempfile import TemporaryDirectory

from builder_check import compare
import candidate
from candidate import require
from kit import digest

REFERENCES = {
    "runner": (
        "candidate-linux-ci.json",
        "66ea251c3ecdbc4964263bb6cc89977e6b4192c014093722a15f66d8d5520943",
        "/home/runner/work/jaba/jaba/dist/candidate-rehearsal/source",
        "/home/runner/.cargo/registry",
    ),
    "local": (
        "candidate-linux.json",
        "6369af1feed655f68c3266e00dcf9668f821394844e9283332a3910994ecbc21",
        "/src/dist/candidate-rehearsal/source",
        "/tmp/agent/.cargo/registry",
    ),
}


def flags(source, registry, reference):
    _, _, target_source, target_registry = REFERENCES[reference]
    mappings = [(source, target_source), (registry, target_registry)]
    for path, _ in mappings:
        require("=" not in str(path) and "\x1f" not in str(path), "Ambiguous path mapping")
    return [f"--remap-path-prefix={path}={prefix}" for path, prefix in mappings]


def build(root, prior, reference):
    source = root / "source"
    target = source / "target"
    cache = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    require(cache.is_absolute(), "Supply an absolute Cargo home")
    registry = (cache / "registry").resolve(strict=True)
    trace = root / "path-replay.json"
    for output in (target, root / "results", trace):
        require(not output.exists() and not output.is_symlink(), "Use a fresh export")
    require((source / "dist/site/index.html").is_file(), "Build the pinned guide first")
    require(candidate.check_source(root, prior["source_index"]) == prior["source"],
            "Wrong source export")
    args = flags(source, registry, reference)
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), SOURCE_DATE_EPOCH="0")
    for key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"):
        require(not env.get(key), f"Unexpected {key}")
    # RUSTFLAGS changes Cargo's object names inside the static archive. Apply
    # only the recorded diagnostic source paths at the rustc invocation.
    # Always use an empty target because Cargo cannot track wrapper changes.
    with TemporaryDirectory(dir=root) as temp:
        wrapper = Path(temp) / "remap"
        wrapper.write_text('#!/bin/sh\nexec "$@" ' + shlex.join(args) + '\n')
        wrapper.chmod(0o700)
        env["RUSTC_WRAPPER"] = str(wrapper)
        command = ["cargo", "build", "--workspace", "--release", "--offline", "--locked"]
        candidate.write(trace, dict(reference=reference, command=command, remap=args,
                                    wrapper_sha256=digest(wrapper), target=str(target),
                                    reference_sha256=REFERENCES[reference][1], source_date_epoch=0))
        subprocess.run(command, check=True, cwd=source, env=env, timeout=1200)
    candidate.assemble(root, prior["source_index"])


def check(root, prior):
    results = root / "results"
    record = results / "candidate.json"
    require(not record.is_symlink(), "Unexpected record link")
    expected = digest(record)
    changes = compare(prior, json.loads(record.read_bytes()))
    print("Recorded differences:", ", ".join(changes) or "none")
    artifacts = [key for key in changes if key not in ("system", "python")
                 and not key.startswith("tools/")]
    require(not artifacts, "Build differs from reference artifacts: " + ", ".join(artifacts))
    candidate.verify(results, expected)
    print("Compiler, runtime, manifest, guide and package hashes match the reference")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("build", "check"))
    parser.add_argument("reference", choices=REFERENCES)
    parser.add_argument("root", type=Path)
    args = parser.parse_args()
    try:
        name, pin, _, _ = REFERENCES[args.reference]
        record = candidate.REPO / "plan" / name
        require(digest(record) == pin, "Unexpected reference record")
        prior = json.loads(record.read_bytes())
        root = args.root.resolve(strict=True)
        if args.action == "build":
            build(root, prior, args.reference)
        check(root, prior)
    except (OSError, KeyError, ValueError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"Rehearsal stopped: {exc}\n")
