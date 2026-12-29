"""Embedded transport for explicit package operations. Python 3.11+."""
import hashlib
import io
import json
import os
from pathlib import Path, PurePosixPath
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
        response = Path(base).joinpath(*parts).open("rb")
    else:
        raise ValueError("HTTPS پکار ده")
    with response:
        data = response.read(limit+1)
    if len(data)>limit:
        raise ValueError("فايل ډېر لوے دے")
    return data

def install(data, cache, expected=None):
    digest = hashlib.sha256(data).hexdigest()
    if expected and digest != expected:
        raise ValueError("SHA-256 سم نه دے")
    dest = Path(cache)/digest
    if dest.is_symlink():
        raise ValueError("زېرمه سمه نه ده")
    size = 0
    with tempfile.TemporaryDirectory(dir=cache) as tmp:
        root = Path(tmp)/"package"
        root.mkdir()
        with tarfile.open(fileobj=io.BytesIO(data),mode="r:gz") as archive:
            prefix = None
            for count, item in enumerate(archive):
                path=PurePosixPath(item.name)
                if count>=4096 or path.is_absolute() or ".." in path.parts or not path.parts:
                    raise ValueError("د بنډل لاره سمه نه ده")
                if prefix is None:
                    prefix=path.parts[0]
                if path.parts[0]!=prefix:
                    raise ValueError("د بنډل لاره سمه نه ده")
                if item.isdir():
                    continue
                if not item.isfile() or item.size<0 or item.size>4194304:
                    raise ValueError("د بنډل فايل سم نه دے")
                size+=item.size
                if size>LIMIT:
                    raise ValueError("بنډل ډېر لوے دے")
                rel=path.parts[1:]
                if rel!=("jaba.toml",) and not (len(rel)>=2 and rel[0]=="src" and rel[-1].endswith(".jaba")):
                    continue
                destfile=root.joinpath(*rel)
                destfile.parent.mkdir(parents=True, exist_ok=True)
                with archive.extractfile(item) as stream, destfile.open("xb") as out:
                    out.write(stream.read())
        if not (root/"jaba.toml").is_file():
            raise ValueError("jaba.toml نشته")
        if dest.exists():
            def contents(folder):
                result={}
                for path in folder.rglob("*"):
                    if path.is_symlink():
                        raise ValueError("زېرمه سمه نه ده")
                    if path.is_file():
                        if path.stat().st_size>4194304:
                            raise ValueError("زېرمه سمه نه ده")
                        result[path.relative_to(folder)]=hashlib.sha256(path.read_bytes()).digest()
                return result
            if contents(dest)!=contents(root):
                raise ValueError("زېرمه بدله شوې ده")
        else:
            root.rename(dest)
    return digest

def main(op, *args):
    if op=="index":
        base,name=args
        print(get(base,name,"index.json",limit=262144).decode())
    elif op=="fetch":
        base,name,version,digest,cache=args
        install(get(base,name,version+".tar.gz"),cache,digest)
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
