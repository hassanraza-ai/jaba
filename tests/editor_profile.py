"""Round-trip two personal settings formats, preserving existing user bytes."""
from pathlib import Path
import subprocess
import sys
import tempfile

script = Path(__file__).resolve().parents[1] / "editors/profile_settings.py"
for client, name, original, conflict in [
        ("helix", "languages.toml", b'# local\r\n[[language]]\r\nname="rust"', b'[[language]]\nname="jaba"'),
        ("sublime", "LSP.sublime-settings", b'{"clients":{"other":{}},"theme":"dark"}',
         b'{"clients":{"jaba":{}}}')]:
    with tempfile.TemporaryDirectory(prefix="زما اېډيټر ") as tmp:
        file = Path(tmp).resolve() / name
        backup = file.with_name("." + name + ".jaba-backup")

        def run(action="connect", apply=True, fail=False):
            flags = ["--apply"] if apply else []
            result = subprocess.run([sys.executable, script, client, action, file, *flags],
                                    timeout=15, capture_output=True)
            assert bool(result.returncode) == fail, result
            return result.stdout

        for bad in [conflict, b"{", b'{"a":0,"a":2}']:
            file.write_bytes(bad)
            run(fail=True)
            assert file.read_bytes() == bad and not backup.exists()
        file.write_bytes(original)
        assert b"jaba" in run(apply=False)
        assert file.read_bytes() == original and not backup.exists()
        run()
        connected = file.read_bytes()
        assert backup.read_bytes() == original and b"jaba" in connected
        run()
        assert file.read_bytes() == connected
        file.write_bytes(connected + b" ")
        run("disconnect", fail=True)
        assert file.read_bytes() == connected + b" " and backup.read_bytes() == original
        file.write_bytes(connected)
        run("disconnect", apply=False)
        assert file.read_bytes() == connected
        run("disconnect")
        assert file.read_bytes() == original and not backup.exists()
        run("disconnect", fail=True)
        print(client, "preview, backup, conflicts and exact removal passed")
