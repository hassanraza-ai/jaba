"""A valid digest must never override the source archive policy."""
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

cli = Path(sys.argv[1]).resolve()
source = Path(__file__).resolve().parents[1] / "examples/package-client/current"


def archive(extra, kind=tarfile.REGTYPE, size=1, repeat=1):
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as tar:
        for f in ("jaba.toml", "src/lib.jaba"):
            tar.add(source / f, arcname="pkg/" + f)
        for i in range(repeat):
            item = tarfile.TarInfo(extra.format(i))
            item.type = kind
            item.size = size
            if kind in (tarfile.SYMTYPE, tarfile.LNKTYPE):
                item.linkname = "pkg/src/lib.jaba"
            tar.addfile(item, io.BytesIO(b"x" * size))
    return out.getvalue()


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    registry = root / "registry"
    package = registry / "marks"
    package.mkdir(parents=True)
    cache = root / "cache"
    env = dict(os.environ, JABA_REGISTRY=str(registry), JABA_CACHE=str(cache))
    subprocess.run([cli, "naway", "app"], cwd=root, env=env, check=True, capture_output=True)
    app = root / "app"
    manifest = (app / "jaba.toml").read_bytes()
    cases = [
        archive("pkg/src/../../escape.jaba"), archive("/src/absolute.jaba"),
        archive(r"pkg/src/..\escape.jaba"), archive("pkg/src/C:/file.jaba"),
        archive("pkg/src/file.jaba:stream.jaba"), archive("pkg/src/sub//file.jaba"),
        archive("pkg/src/./file.jaba"), archive("pkg/src/LIB.jaba"),
        archive("pkg/src/lib.jaba"), archive("second/src/file.jaba"),
        archive("pkg/a", tarfile.SYMTYPE, 0), archive("pkg/b", tarfile.LNKTYPE, 0),
        archive("pkg/pipe", tarfile.FIFOTYPE, 0),
        archive("pkg/huge", size=4194305), archive("pkg/{}", size=4194304, repeat=8),
        archive("pkg/{}", size=0, repeat=4095), gzip.compress(bytes(36 * 1024**2 + 1)),
        archive("pkg/ok")[:-4],
    ]
    for i, data in enumerate(cases):
        digest = hashlib.sha256(data).hexdigest()
        (package / "index.json").write_text(json.dumps({"1.1.0": digest}))
        (package / "1.1.0.tar.gz").write_bytes(data)
        result = subprocess.run([cli, "shamil_ka", "marks"], cwd=app, env=env,
                                capture_output=True, text=True, timeout=20)
        assert result.returncode == 2 and "J6023" in result.stderr, (i, result)
        assert (app / "jaba.toml").read_bytes() == manifest
        assert not (app / "jaba.lock").exists() and not list(cache.iterdir())
        assert not (root / "escape.jaba").exists()
print(len(cases), "invalid packages rejected with matching digests")
