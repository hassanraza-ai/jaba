const fs = require("node:fs"),
  path = require("node:path"),
  os = require("node:os"),
  assert = require("node:assert/strict");
const { project, compiler } = require("../editors/vscode/paths");
const root = fs.mkdtempSync(path.join(os.tmpdir(), "ژبه "));
try {
  const inner = path.join(root, "بل کور");
  fs.mkdirSync(inner);
  const file = path.join(inner, "a.jaba");
  assert.equal(project(file, root), undefined);
  for (const dir of [root, inner]) {
    fs.writeFileSync(path.join(dir, "jaba.toml"), "");
    assert.equal(project(file, root), fs.realpathSync(dir));
  }
  assert.equal(project(path.join(root, "other.jaba"), inner), undefined);
  assert.equal(compiler("./jaba"), undefined);
  assert.equal(compiler(process.execPath), fs.realpathSync(process.execPath));
  assert.equal(compiler(path.join(root, "missing")), undefined);
} finally {
  fs.rmSync(root, { recursive: true });
}

// An editor opened from the desktop can have no terminal PATH at all.
const original = process.env.PATH;
const base = fs.mkdtempSync(path.join(os.tmpdir(), "ژبه IDE "));
try {
  const name = process.platform === "win32" ? "jaba.exe" : "jaba";
  const makeKit = (id, nested) => {
    const folder = path.join(base, "jaba-" + id, nested ? "kit" : "");
    fs.mkdirSync(path.join(folder, "bin"), { recursive: true });
    const exe = path.join(folder, "bin", name);
    fs.writeFileSync(exe, "do not execute", { mode: 0o755 });
    fs.writeFileSync(path.join(folder, "jaba-kit.json"), JSON.stringify({
      schema: 1, id, host: nested ? "windows-x86_64" : "macos-aarch64", protocol: "LSP", server: "x", compiler: "x",
      files: { ["bin/" + name]: "test" },
    }));
    return fs.realpathSync(exe);
  };
  const first = makeKit("0.12.0-beta.1-macos-aarch64", false);
  const locations = [{ root: base, host: "macos-aarch64" }, { root: base, nested: true, host: "windows-x86_64" }];
  process.env.PATH = ".";
  assert.equal(compiler("", locations), first);
  assert.equal(compiler("./jaba", locations), undefined);
  assert.equal(compiler(path.join(base, "missing"), locations), undefined);
  assert.equal(compiler("", [{ root: base, host: "macos-x86_64" }]), undefined);
  const second = makeKit("0.9.0-dev.abc123456789-windows-x86_64", true);
  assert.equal(compiler("", locations), undefined);
  assert.equal(compiler(second, locations), second);
  process.env.PATH = path.dirname(first);
  assert.equal(compiler("", locations), first);
  assert.equal(compiler(second, locations), second);
  process.env.PATH = "";
  assert.equal(compiler("", [{ command: second }]), second);
  assert.equal(compiler("", [{ root: "." }]), undefined);
} finally {
  process.env.PATH = original;
  fs.rmSync(base, { recursive: true });
}
