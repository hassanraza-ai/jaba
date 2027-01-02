"""Private source registry. Embedded alongside transport.py by packages.rs."""
import re
from datetime import datetime, timezone

INDEX_LIMIT = 262144


def require(condition, message="د زېرمې معلومات سم نه دي"):
    if not condition:
        raise ValueError(message)


def unique(pairs):
    result = dict(pairs)
    require(len(result) == len(pairs))
    return result


def label(value):
    return (isinstance(value, str) and 0 < len(value) <= 256
            and value == value.strip() and value.isprintable())


def check_info(info):
    require(set(info) == {"authors", "source", "license", "targets"})
    for key in ("authors", "targets"):
        require(isinstance(info[key], list) and info[key] and all(map(label, info[key])))
    require(label(info["source"]) and label(info["license"]))
    for target in info["targets"]:
        require(target == "any" or re.fullmatch("[a-z0-9_]+-[a-z0-9_]+", target))


def check_index(index, name):
    require(set(index) == {"schema", "name", "owner", "releases", "audit"})
    require(type(index["schema"]) is int and index["schema"] == 1 and index["name"] == name)
    require(label(index["owner"]) and isinstance(index["releases"], dict))
    require(isinstance(index["audit"], list) and index["audit"])
    state = {}
    for event in index["audit"]:
        require(set(event) == {"at", "actor", "action", "version", "sha256", "reason"})
        version = event["version"]
        require(event["actor"] == index["owner"] and label(event["at"]))
        require(event["sha256"] == index["releases"][version]["sha256"])
        if event["action"] == "publish":
            require(version not in state and event["reason"] is None)
            state[version] = None
        else:
            require(label(event["reason"]) and version in state)
            require(event["action"] == ("withdraw" if state[version] is None else "restore"))
            state[version] = event["reason"] if event["action"] == "withdraw" else None
    require(state.keys() == index["releases"].keys())
    for version, item in index["releases"].items():
        require(set(item) == {"info", "compiler", "dependencies", "sha256", "withdrawn"})
        require(item["withdrawn"] == state[version] and label(item["compiler"]))
        require(isinstance(item["dependencies"], dict) and re.fullmatch("[a-f0-9]{64}", item["sha256"]))
        check_info(item["info"])


def load_index(base, name):
    index = json.loads(get(base, name, "index.json", limit=INDEX_LIMIT), object_pairs_hook=unique)
    require(isinstance(index, dict))
    if "schema" in index:
        check_index(index, name)
    else:
        # Legacy, read-only digest maps.
        for digest in index.values():
            require(isinstance(digest, str) and re.fullmatch("[a-f0-9]{64}", digest))
    return index


def candidates(base, name, target):
    index = load_index(base, name)
    if "schema" not in index:
        return {v: {"checksum": d} for v, d in index.items()}
    result = {}
    for v, item in index["releases"].items():
        targets = item["info"]["targets"]
        if item["withdrawn"] is None and ("any" in targets or target in targets):
            result[v] = {"checksum": item["sha256"], "compiler": item["compiler"]}
    return result


def check_manifest(files, name, version, record=None):
    manifest = tomllib.loads(files["jaba.toml"].decode())
    package = manifest["package"]
    require(package["name"] == name and package["version"] == version
            and package["entry"].startswith("src/") and package["entry"] in files,
            "د بنډل نوم، نسخه يا فايل سم نه دے")
    deps = manifest.get("dependencies", {})
    require(not any(isinstance(spec, dict) and "path" in spec for spec in deps.values()),
            "ځايي بنډل نه شي خپرېدے")
    if record is not None:
        require(package["compiler"] == record["compiler"] and deps == record["dependencies"],
                "د بنډل معلومات له فايل سره سمون نه خوري")
    return package["compiler"], deps


def fetch(base, name, version, digest, cache, target):
    index = load_index(base, name)
    record = None
    if "schema" in index:
        record = index["releases"][version]
        targets = record["info"]["targets"]
        require("any" in targets or target in targets)
        require(record["withdrawn"] is None and record["sha256"] == digest)
    else:
        require(index[version] == digest)
    install(get(base, name, version + ".tar.gz"), cache, digest, (name, version, record))


def bundle(name, version, paths):
    out = io.BytesIO()
    with gzip.GzipFile(fileobj=out, mode="wb", mtime=0) as stream:
        with tarfile.open(fileobj=stream, mode="w") as tar:
            for path in sorted(paths):
                checked_parts(path)
                content = get(str(Path.cwd()), *path.split("/"), limit=4194304)
                item = tarfile.TarInfo(f"{name}-{version}/{path}")
                item.size = len(content)
                tar.addfile(item, io.BytesIO(content))
    require(out.tell() <= LIMIT, "بنډل ډېر لوے دے")
    return out.getvalue()


def replace(path, data):
    with tempfile.TemporaryDirectory(dir=path.parent) as directory:
        tmp = Path(directory) / "next"
        tmp.write_bytes(data)
        os.replace(tmp, path)


def change(base, folder, action, name, version, arg):
    actor = os.environ.get("JABA_OPERATOR")
    require(label(actor), "JABA_OPERATOR وټاکه")
    path = folder / "index.json"
    if path.exists() or path.is_symlink():
        index = load_index(base, name)
        require(index.get("owner") == actor, "يوازې د بنډل خاوند دا کار کولے شي")
    else:
        require(action == "publish", "بنډل نشته")
        index = dict(schema=1, name=name, owner=actor, releases={}, audit=[])
    releases = index["releases"]
    archive = folder / (version + ".tar.gz")
    reason = None
    if action == "publish":
        require(version not in releases, "دا نسخه مخکې خپره شوې ده")
        info = tomllib.loads(get(str(Path.cwd()), "jaba-package.toml", limit=16384).decode())
        check_info(info)
        data = bundle(name, version, json.loads(arg))
        compiler, deps = check_manifest(unpack(data), name, version)
        digest = hashlib.sha256(data).hexdigest()
        releases[version] = dict(info=info, compiler=compiler, dependencies=deps,
                                 sha256=digest, withdrawn=None)
        if archive.exists() or archive.is_symlink():
            require(get(base, name, archive.name) == data, "د نسخې فايل بدل شوے دے")
    else:
        reason = arg
        require(label(reason), "وجه وليکه")
        require(version in releases, "نسخه نشته")
        item = releases[version]
        digest = item["sha256"]
        require((item["withdrawn"] is None) == (action == "withdraw"), "د نسخې حالت وګوره")
        if action == "restore":
            data = get(base, name, archive.name)
            require(hashlib.sha256(data).hexdigest() == digest, "SHA-256 سم نه دے")
            check_manifest(unpack(data), name, version, item)
        item["withdrawn"] = reason if action == "withdraw" else None
    index["audit"].append(dict(at=datetime.now(timezone.utc).isoformat(), actor=actor,
                               action=action, version=version, sha256=digest, reason=reason))
    check_index(index, name)
    encoded = json.dumps(index, ensure_ascii=False, sort_keys=True, indent=2).encode()
    require(len(encoded) <= INDEX_LIMIT, "د زېرمې لړ ډېر لوے دے")
    if action == "publish" and not archive.exists():
        replace(archive, data)
    replace(path, encoded)
    print("بشپړ شو", name, version, digest)


def operator(base, action, name, *args):
    root = Path(base)
    require(root.is_absolute() and root.is_dir() and not root.is_symlink(),
            "JABA_REGISTRY د ځايي زېرمې بشپړه لاره وټاکه")
    if action == "search":
        for folder in sorted(root.iterdir()):
            if (name.casefold() in folder.name.casefold() and not folder.is_symlink()
                    and (folder / "index.json").is_file()):
                index = load_index(base, folder.name)
                print(json.dumps(index, ensure_ascii=False, sort_keys=True))
        return
    checked_parts(name)
    if action == "audit":
        index = load_index(base, name)
        require("audit" in index, "تاريخ نشته")
        print(json.dumps(index["audit"], ensure_ascii=False))
        return
    require(action in ("publish", "withdraw", "restore"))
    folder = root / name
    require(not folder.is_symlink(), "د زېرمې لاره سمه نه ده")
    if action == "publish":
        folder.mkdir(exist_ok=True)
    require(folder.is_dir(), "بنډل نشته")
    guard = folder / ".writing"
    try:
        guard.mkdir()
    except FileExistsError:
        raise ValueError("زېرمه بوخته ده، بيا هڅه وکړه")
    try:
        change(base, folder, action, name, *args)
    finally:
        guard.rmdir()
