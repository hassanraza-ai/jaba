import fs from "node:fs";
import assert from "node:assert/strict";
const mod = new WebAssembly.Module(
  fs.readFileSync("dist/playground/jaba.wasm"),
);
assert.deepEqual(WebAssembly.Module.imports(mod), []);
export function run(src, other = {}, stdin = "", mode = "run") {
  const bytes = Buffer.from(
    JSON.stringify({ files: { "main.jaba": src, ...other }, stdin, mode }),
  );
  const e = new WebAssembly.Instance(mod, {}).exports;
  assert.ok(bytes.length <= e.input_capacity());
  new Uint8Array(e.memory.buffer, e.input(), bytes.length).set(bytes);
  const a = e.run(bytes.length);
  return JSON.parse(
    Buffer.from(
      e.memory.buffer,
      Number(a & 0xffffffffn),
      Number(a >> 32n),
    ).toString(),
  );
}
