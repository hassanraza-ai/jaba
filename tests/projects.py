"""Project commands must also work from a relocated binary without an IDE."""
from pathlib import Path
import subprocess as sp
import sys
import tempfile

cli = Path(sys.argv[1]).resolve()
calls = 0

def run(cwd, *args, status=0, code=None):
    global calls
    r = sp.run([cli, *args], cwd=cwd, text=True, capture_output=True, timeout=40)
    assert r.returncode == status, (args, r)
    if code:
        assert code in r.stderr, r
    calls += 1
    return r.stdout

with tempfile.TemporaryDirectory(prefix="ژبه ") as tmp:
    root = Path(tmp)
    for command in ("نوی", "naway"):
        parent = root/command
        parent.mkdir()
        run(parent, command, "سلام")
        project = parent/"سلام"
        manifest = project/"jaba.toml"
        original = manifest.read_text()
        main = project/"src/main.jaba"
        assert main.read_text() == 'وليکه("سلام دنيا")\n'
        run(project, "وګوره")
        assert run(project, "wachalawa") == "سلام دنيا\n"
        run(project, "jor", "kra", "--release")
        assert sp.check_output([project/"سلام"], text=True) == "سلام دنيا\n"
        run(project, "جوړ", "کړه", "-o", "other")
        assert (project/"other").is_file()
        main.write_text("وليکه(7)")
        run(parent, command, "سلام", status=2, code="J6003")
        assert main.read_text() == "وليکه(7)"
        assert run(project, "وچلوه") == "7\n"
    assert (root/"نوی/سلام/jaba.toml").read_text() == original
    run(root, "wagora", status=2, code="J6000")
    run(root, "naway", "../bad", status=2, code="J6001")
    for change, code in [
        ('version = "abc"', "J6002"), ('compiler = "99.0.0"', "J6005"),
        ('entry = "../main.jaba"', "J6004"), ('entry = "/etc/passwd"', "J6004"),
        ('entry = "src/../main.jaba"', "J6004"), ('entry = "src/missing.jaba"', "J6004")
    ]:
        key = change.split()[0]
        manifest.write_text("\n".join(change if line.startswith(key+" ") else line
                                      for line in original.splitlines()))
        run(project, "wagora", status=2, code=code)
    run(project, "wagora", "src/main.jaba")
    manifest.write_text(original)
    outside=root/"outside.jaba"
    main.rename(outside)
    main.symlink_to(outside)
    run(project,"wagora",status=2,code="J6004")
print(calls, "project CLI calls passed")
