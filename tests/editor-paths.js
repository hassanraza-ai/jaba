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
