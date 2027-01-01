"""Check a local TUF metadata mirror and a pre-extracted kit. No network access."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import sys
from urllib.parse import urlsplit

from tuf.api import exceptions
from tuf.ngclient import Updater
from tuf.ngclient.fetcher import FetcherInterface

sys.dont_write_bytecode = True
import kit
from kit_manager import locked, manage, read_state

CHANNELS = ("development", "beta", "stable", "nightly")


class LocalMetadata(FetcherInterface):
    """Expose regular files at the root of a transferred, untrusted metadata mirror."""

    def __init__(self, directory):
        self.directory = directory

    def _fetch(self, url):
        name = urlsplit(url).path.removeprefix("/")
        if not re.fullmatch(r"[A-Za-z0-9_-]+(?:[.][A-Za-z0-9_-]+)*[.]json", name):
            raise ValueError("Unexpected metadata name")
        file = self.directory / name
        if file.is_symlink() or not file.is_file():
            raise exceptions.DownloadHTTPError("Missing metadata", 404)
        with file.open("rb") as stream:
            while chunk := stream.read(65536):
                yield chunk


def check(root, mirror, bootstrap, pin, source, channel, apply=False):
    if channel not in CHANNELS or hashlib.sha256(bootstrap).hexdigest() != pin:
        raise ValueError("Check the channel and independent root fingerprint")
    if any(root.resolve().is_relative_to(folder.resolve()) or folder.resolve().is_relative_to(root.resolve())
           for folder in (source, mirror)):
        raise ValueError("Keep the private store separate from transferred inputs")
    if root.is_symlink():
        raise ValueError("Use a private store without links")
    root.mkdir(mode=0o700, parents=True, exist_ok=True)
    cache = root / "metadata"
    with locked(cache):
        store = root / "kits"
        if store.is_symlink():
            raise ValueError("Unexpected link in store")
        state = read_state(store / "state.json")
        previous = state.get("channel")
        if (previous and (previous["name"] != channel or previous["root"] != pin)
                or not previous and state["kits"]):
            raise ValueError("Use a dedicated store for each channel and publisher")
        # Refresh through the standard TUF client. Save trusted metadata even on
        # preview so a subsequent invocation cannot roll back a fresh timestamp.
        updater = Updater(str(cache), "https://offline.invalid/", bootstrap=bootstrap,
                          fetcher=LocalMetadata(mirror))
        updater.refresh()
        target = updater.get_targetinfo(f"{channel}/{kit.HOST}/{kit.MANIFEST}")
        if target is None or "sha256" not in target.hashes:
            raise ValueError("No signed manifest for this channel and host")
        manifest = source / kit.MANIFEST
        if manifest.is_symlink() or not manifest.is_file():
            raise ValueError("Missing manifest")
        with manifest.open("rb") as stream:
            target.verify_length_and_hashes(stream)
        digest = target.hashes["sha256"]
        info = kit.verify(source, digest)
        metadata = target.custom
        if (not isinstance(metadata, dict) or metadata.get("host") != kit.HOST
                or metadata.get("channel") != channel or metadata.get("id") != info["id"]
                or metadata.get("scope") != "private" or type(metadata.get("build")) is not int
                or metadata["build"] < 1):
            raise ValueError("Incompatible channel metadata")
        if ((channel == "beta") != (info["compiler"] in kit.SUPPORTED_BETAS)
                or channel == "stable"):
            raise ValueError("No compatible compiler for this channel")
        policy = dict(name=channel, root=pin, build=metadata["build"], digest=digest)
        options = dict(source=source, digest=digest, policy=policy)
        action = "update" if state["current"] else "install"
        preview = json.loads(manage(store, action, preview=True, **options))
        preview.update(channel=channel, build=metadata["build"], manifest=digest,
                       bytes=sum((source / name).stat().st_size for name in info["files"]),
                       previous=state["current"])
        if apply:
            # Use the trusted checkout's doctor, never an incoming helper.
            with tempfile.TemporaryDirectory(dir=root) as tmp:
                private = Path(tmp) / "verified"
                shutil.copytree(source, private, symlinks=True)
                kit.verify(private, digest)
                subprocess.run([sys.executable, Path(__file__).resolve().with_name("editor_doctor.py"),
                                "--native", "--compiler", (private / kit.CLI).resolve(strict=True)],
                               cwd=tmp, check=True, timeout=90, stdout=subprocess.DEVNULL)
                options["source"] = private
                manage(store, action, **options)
        return preview


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for item in ("store", "mirror", "root", "source"):
        parser.add_argument(item, type=Path)
    parser.add_argument("--root-sha256", required=True)
    parser.add_argument("--channel", required=True, choices=CHANNELS)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    try:
        result = check(args.store, args.mirror, args.root.read_bytes(), args.root_sha256,
                       args.source, args.channel, args.apply)
        print(json.dumps(result, ensure_ascii=False, indent=2))
    except (exceptions.RepositoryError, exceptions.DownloadError, KeyError, TypeError,
            OSError, ValueError, subprocess.SubprocessError) as exc:
        sys.exit(f"غلطي — {exc}")
