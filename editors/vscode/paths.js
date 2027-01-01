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
// Never use an open project's settings or directory for executable discovery.
function systemLocations() {
  if (process.platform === "win32") {
    const roots = [process.env.ProgramFiles];
    if (process.env.LOCALAPPDATA)
      roots.push(path.join(process.env.LOCALAPPDATA, "Programs"));
    return roots.filter(Boolean).map((root) => ({ root, nested: true, host: "windows-x86_64" }));
  }
  if (process.platform === "darwin") return [{ root: "/opt", host: process.arch === "arm64" ? "macos-aarch64" : "macos-x86_64" }];
  return [{ command: "/usr/bin/jaba" }];
}
function executable(file) {
  if (!path.isAbsolute(file)) return;
  try {
    fs.accessSync(file, fs.constants.X_OK);
    if (fs.statSync(file).isFile()) return fs.realpathSync(file);
  } catch {}
}
function installed(locations, name) {
  const candidates = new Set();
  for (const { command, root, nested, host } of locations) {
    if (command) {
      const found = executable(command);
      if (found) candidates.add(found);
      continue;
    }
    if (!path.isAbsolute(root)) continue;
    let entries;
    try {
      entries = fs.readdirSync(root, { withFileTypes: true });
    } catch {
      continue;
    }
    for (const item of entries) {
      if (!item.isDirectory() || !/^jaba-[0-9][a-z0-9.-]+-[a-z]+-[a-z0-9_]+$/.test(item.name))
        continue;
      const kit = path.join(root, item.name, nested ? "kit" : "");
      try {
        const manifest = path.join(kit, "jaba-kit.json");
        const stat = fs.lstatSync(manifest);
        if (!stat.isFile() || stat.size > 1024 * 1024) continue;
        const info = JSON.parse(fs.readFileSync(manifest, "utf8"));
        if (!host || info.host !== host || info.schema !== 1 || "jaba-" + info.id !== item.name ||
            info.protocol !== "LSP" || info.server !== info.compiler ||
            !info.files?.["bin/" + name]) continue;
        const found = executable(path.join(kit, "bin", name));
        if (found && inside(fs.realpathSync(root), found)) candidates.add(found);
      } catch {}
    }
  }
  // Never guess a release channel when two installations disagree.
  if (candidates.size === 1) return candidates.values().next().value;
}
function compiler(explicit, locations = systemLocations()) {
  if (explicit) return executable(explicit);
  const name = process.platform === "win32" ? "jaba.exe" : "jaba";
  for (const dir of (process.env.PATH || "").split(path.delimiter)) {
    if (!path.isAbsolute(dir)) continue;
    const file = executable(path.join(dir, name));
    if (file) return file;
  }
  return installed(locations, name);
}
module.exports = { project, compiler };
