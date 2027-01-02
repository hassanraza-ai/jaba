"""Embedded transport for explicit package operations. Python 3.11+."""
import gzip
import tomllib
import hashlib
import io
import json
import os
from pathlib import Path, PureWindowsPath
import sys
import tarfile
import tempfile
import urllib.parse
import urllib.request

LIMIT = 32 * 1024 * 1024

class Direct(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None

def get(base, *parts, limit=LIMIT, upload=None):
    if base.startswith("https://"):
        url = base.rstrip("/") + "/" + "/".join(urllib.parse.quote(p, safe="") for p in parts)
        headers = {"User-Agent":"Jaba-packages"}
        if upload is not None:
            token = os.environ.get("JABA_TOKEN")
            if not token:
                raise ValueError("JABA_TOKEN")
            headers.update({"Authorization":"Bearer "+token, "Content-Type":"application/gzip"})
        req = urllib.request.Request(url, data=upload, headers=headers)
        response = urllib.request.build_opener(Direct).open(req, timeout=30)
    elif upload is None and Path(base).is_absolute():
        # A local mirror for offline distribution and conformance fixtures.
        path = Path(base)
        for part in parts:
            checked_parts(part)
            path = path / part
            if path.is_symlink():
                raise ValueError("د زېرمې لاره سمه نه ده")
        if not path.is_file():
            raise ValueError(f"بنډل يا نسخه نشته — {parts[-1]}")
        response = path.open("rb")
    else:
        raise ValueError("HTTPS پکار ده")
    with response:
        data = response.read(limit+1)
    if len(data)>limit:
        raise ValueError("فايل ډېر لوے دے")
    return data

def checked_parts(name):
    parts = name.split("/")
    if len(parts) > 128 or any(
        not p or p.endswith((" ", ".")) or ":" in p or "\\" in p
        or PureWindowsPath(p).is_reserved() or any(ord(c) < 32 for c in p)
        for p in parts
    ):
        raise ValueError("د بنډل لاره سمه نه ده")
    return parts


def unpack(data):
    # Bound decompression before tarfile parses even extended headers.
    with gzip.GzipFile(fileobj=io.BytesIO(data)) as stream:
        raw = stream.read(LIMIT + 4194304 + 1)
    if len(raw) > LIMIT + 4194304:
        raise ValueError("بنډل ډېر لوے دے")
    size = 0
    prefix = None
    files = {}
    seen = set()
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r:") as archive:
        for count, item in enumerate(archive):
            parts = checked_parts(item.name)
            if prefix is None:
                prefix = parts[0]
            key = item.name.casefold()
            if count >= 4096 or parts[0] != prefix or key in seen:
                raise ValueError("د بنډل لاره سمه نه ده")
            seen.add(key)
            if item.isdir() and item.size == 0:
                continue
            if (item.type not in (tarfile.REGTYPE, tarfile.AREGTYPE)
                    or item.sparse is not None or not 0 <= item.size <= 4194304):
                raise ValueError("د بنډل فايل سم نه دے")
            size += item.size
            if size > LIMIT:
                raise ValueError("بنډل ډېر لوے دے")
            rel = "/".join(parts[1:])
            if rel == "jaba.toml" or (rel.startswith("src/") and rel.endswith(".jaba")):
                with archive.extractfile(item) as src:
                    files[rel] = src.read()
    if "jaba.toml" not in files or len(files["jaba.toml"]) > 262144:
        raise ValueError("jaba.toml سم نه دے")
    if len(files) < 2:
        raise ValueError("د بنډل سرچينه نشته")
    return files


def verify_cache(dest, files):
    if dest.is_symlink() or not dest.is_dir():
        raise ValueError("زېرمه سمه نه ده")
    found = set()
    for path in dest.rglob("*"):
        if path.is_symlink():
            raise ValueError("زېرمه سمه نه ده")
        if path.is_dir():
            continue
        name = path.relative_to(dest).as_posix()
        if name not in files or not path.is_file() or path.stat().st_nlink != 1:
            raise ValueError("زېرمه بدله شوې ده")
        with path.open("rb") as src:
            if src.read(len(files[name]) + 1) != files[name]:
                raise ValueError("زېرمه بدله شوې ده")
        found.add(name)
    if found != files.keys():
        raise ValueError("زېرمه بدله شوې ده")


def install(data, cache, expected=None, identity=None):
    digest = hashlib.sha256(data).hexdigest()
    if expected and digest != expected:
        raise ValueError("SHA-256 سم نه دے")
    files = unpack(data)
    if identity:
        manifest = tomllib.loads(files["jaba.toml"].decode())
        package = manifest["package"]
        if ((package["name"], package["version"]) != identity
                or package["entry"] not in files):
            raise ValueError("د بنډل نوم، نسخه يا فايل سم نه دے")
    dest = Path(cache) / digest
    with tempfile.TemporaryDirectory(dir=cache) as tmp:
        root = Path(tmp) / "package"
        root.mkdir()
        for rel, content in files.items():
            target = root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as out:
                out.write(content)
        if dest.is_symlink():
            raise ValueError("زېرمه سمه نه ده")
        if not dest.exists():
            try:
                root.rename(dest)
                return digest
            except OSError:
                # Another downloader may have installed this digest first.
                if not dest.exists():
                    raise
        verify_cache(dest, files)
    return digest

def main(op, *args):
    if op=="index":
        base,name=args
        print(get(base,name,"index.json",limit=262144).decode())
    elif op=="fetch":
        base,name,version,digest,cache=args
        install(get(base,name,version+".tar.gz"),cache,digest,(name,version))
    elif op=="github":
        repo,ref,cache=args
        mirror=os.environ.get("JABA_GITHUB_MIRROR")
        api=mirror or "https://api.github.com"
        archive=mirror or "https://codeload.github.com"
        parts=repo.split("/")
        rev=json.loads(get(api,"repos",*parts,"commits",ref,limit=1048576))["sha"]
        if len(rev)!=40 or any(c not in "0123456789abcdef" for c in rev):
            raise ValueError("Git revision")
        if len(ref)==40 and ref.lower()!=rev:
            raise ValueError("Git revision")
        print(rev,install(get(archive,*parts,"tar.gz",rev),cache))
    elif op=="publish":
        base,name,version,files=args
        buffer=io.BytesIO()
        with tarfile.open(fileobj=buffer,mode="w:gz") as archive:
            for f in json.loads(files):
                archive.add(f,arcname=f"{name}-{version}/{f}",recursive=False)
        get(base,name,version+".tar.gz",limit=65536,upload=buffer.getvalue())
        print(name,version)
    else:
        raise ValueError("ناسم کار")

try:
    main(*sys.argv[1:])
except Exception as exc:
    print(str(exc),file=sys.stderr)
    sys.exit(1)
