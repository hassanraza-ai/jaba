"""Exercise an internal Complete kit in disposable, disconnected Ubuntu containers."""
import argparse
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import kit
import kit_manager

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("folder", type=Path)
parser.add_argument("--sha256", required=True)
args = parser.parse_args()
root = args.folder.resolve(strict=True)
info = kit.verify(root, args.sha256)
assert info.get("toolchain") == kit.COMPLETE

# No apt, sudo, shell startup edits, developer image or network.
container = ["docker", "run", "--rm", "--read-only", "--network", "none",
             "--tmpfs", "/tmp:exec,size=2g,mode=1777", "-w", "/tmp"]
start = r'''
set -eu
for tool in clang clang-18 gcc zig ld python3; do
    if command -v "$tool"; then exit 1; fi
done
export HOME=/tmp/home
mkdir "$HOME"
old=$PATH
start=$EPOCHREALTIME
'''
work = r'''
export PATH="$kit/bin:$old"
test "$(command -v jaba)" = "$kit/bin/jaba"
test "$(jaba wachalawa "$kit/examples/salam.jaba")" = 'سلام دنيا'
echo "greeting $EPOCHREALTIME"
cp -R "$kit/examples/school" school
cd school
test "$(jaba wachalawa)" = $'18\n20'
echo "school $EPOCHREALTIME"
cd ..
test "$(jaba wachalawa "$kit/examples/salam.jaba")" = 'سلام دنيا'
test "$(cd school && jaba wachalawa --release)" = $'18\n20'
echo "repeat $EPOCHREALTIME"
'''
install = r'''
echo "$1  /media/complete.tar.gz" | sha256sum -c -
kit="/tmp/Jaba ژبه"
mkdir "$kit"
tar -xzf /media/complete.tar.gz -C "$kit"
echo "start $start"
echo "installed $EPOCHREALTIME"
du -sb "$kit"
'''
repair = r'''
jaba jor kra "$kit/examples/salam.jaba" -o original
header=toolchain/lib/libc/include/generic-glibc/stdio.h
mv "$kit/$header" missing
if jaba jor kra "$kit/examples/salam.jaba" -o original 2>diagnostic; then exit 1; fi
grep -q 'matching compiler' diagnostic
test "$(./original)" = 'سلام دنيا'
echo "rejected $EPOCHREALTIME"
echo "$1  /media/complete.tar.gz" | sha256sum -c -
tar -xzf /media/complete.tar.gz -C "$kit" "./$header"
cmp missing "$kit/$header"
jaba halat --native --json
echo "repaired $EPOCHREALTIME"
du -sb "$HOME"
export PATH="$old"
test "$PATH" = "$old"
if command -v jaba; then exit 1; fi
# Discard only this isolated container's temporary mount on exit.
'''
with tempfile.TemporaryDirectory() as tmp:
    temp = Path(tmp)
    archive = temp / "complete.tar.gz"
    sp.run(["tar", "-czf", archive, "-C", root, "."], check=True, timeout=180)
    sha = kit.digest(archive)
    print("Archive bytes", archive.stat().st_size, sha, flush=True)
    sp.run([*container, "-u", "1000:1000", "-v", f"{archive}:/media/complete.tar.gz:ro",
            "ubuntu:24.04", "bash", "-c", start+install+work+repair, "test", sha],
           check=True, timeout=350)
    for uid, mount in [(1000, "/opt/jaba"), (1001, "/media/ژبه kit")]:
        sp.run([*container, "-u", f"{uid}:{uid}", "-v", f"{root}:{mount}:ro",
                "ubuntu:24.04", "bash", "-c", start+'kit="$1"\n'+work, "test", mount],
               check=True, timeout=250)
        print("Read-only offline", uid, mount, flush=True)
    # An editor/doctor must not silently switch to a local C compiler.
    env = dict(os.environ, PATH=str(root/"bin"), HOME=tmp, JABA_CC="invalid")
    health = json.loads(sp.check_output([root/kit.CLI, "halat", "--json", "--show-paths"],
                                        env=env, timeout=60))
    doctor = json.loads(sp.check_output([sys.executable, root/"scripts/editor_doctor.py",
                                        "--native", "--show-paths"], env=env, cwd=temp, timeout=120))
    assert doctor["native_build"] and doctor["toolchain"] == health["toolchain"] == kit.COMPLETE
    assert Path(doctor["linker"]).samefile(health["paths"]["driver"])
    store = temp / "store"
    installed = kit_manager.manage(store, "install", source=root, digest=args.sha256)
    assert installed.samefile(store/info["id"]/kit.CLI)
    header = installed.parents[1]/"toolchain/lib/libc/include/generic-glibc/stdio.h"
    header.unlink()
    try:
        kit_manager.manage(store, "repair", source=root, digest="0"*64)
    except ValueError:
        assert not header.exists()
    else:
        raise AssertionError("Unexpected repair from an unverified source")
    kit_manager.manage(store, "repair", source=root, digest=args.sha256)
    assert header.is_file()
    kit_manager.manage(store, "uninstall", name=info["id"])
    assert not installed.exists() and not json.loads((store/"state.json").read_text())["kits"]
    kit.verify(root, args.sha256)
    print("Doctor, rejected repair, recovery and removal passed")
