"use strict";
const path = require("node:path");
const fs = require("node:fs");
function inside(root, file) {
  const rel = path.relative(root, file);
  return (
    !path.isAbsolute(rel) && rel !== ".." && !rel.startsWith(".." + path.sep)
  );
}
function project(file, folder) {
  if (!file || !folder) return;
  const root = fs.realpathSync(folder);
  let dir = fs.realpathSync(path.dirname(file));
  while (inside(root, dir)) {
    const manifest = path.join(dir, "jaba.toml");
    if (fs.existsSync(manifest) && fs.lstatSync(manifest).isFile()) return dir;
    if (dir === root) break;
    dir = path.dirname(dir);
  }
}
function compiler(explicit) {
  const name = process.platform === "win32" ? "jaba.exe" : "jaba";
  const choices = explicit
    ? [explicit]
    : (process.env.PATH || "")
        .split(path.delimiter)
        .filter((p) => path.isAbsolute(p))
        .map((p) => path.join(p, name));
  for (const p of choices) {
    if (!path.isAbsolute(p)) continue;
    try {
      fs.accessSync(p, fs.constants.X_OK);
      if (fs.statSync(p).isFile()) return fs.realpathSync(p);
    } catch {}
  }
}
module.exports = { project, compiler };
