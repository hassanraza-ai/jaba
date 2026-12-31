// Exercise the engine repeatedly even though the site discards each worker.
import fs from "node:fs";
import assert from "node:assert/strict";
import vm from "node:vm";
const module = new WebAssembly.Module(
  fs.readFileSync("dist/playground/jaba.wasm"),
);
const e = new WebAssembly.Instance(module, {}).exports;
const cap = e.input_capacity();
assert.equal(cap, 512 * 1024);
assert.equal(e.run(cap + 1), 0n);
assert.equal(e.run(0), 0n);
new Uint8Array(e.memory.buffer, e.input(), cap).fill(255);
assert.equal(e.run(cap), 0n);
const text = "a".repeat(32000);
const bytes = Buffer.from(
  JSON.stringify({ files: { "main.jaba": 'وليکه("' + text + '")' } }),
);
let warm;
for (let i = 1; i <= 180; i++) {
  new Uint8Array(e.memory.buffer, e.input(), bytes.length).set(bytes);
  const result = e.run(bytes.length);
  const output = Buffer.from(
    e.memory.buffer,
    Number(result & 0xffffffffn),
    Number(result >> 32n),
  );
  assert.equal(JSON.parse(output.toString()).output, text + "\n");
  if (i === 10) warm = e.memory.buffer.byteLength;
}
assert.ok(e.memory.buffer.byteLength <= warm + 2 * 65536);
const messages = [];
const worker = { Uint8Array, TextDecoder, postMessage: (x) => messages.push(x) };
vm.runInNewContext(fs.readFileSync("dist/playground/worker.js", "utf8"), worker);
worker.onmessage({ data: { module, bytes: new Uint8Array(cap + 1) } });
worker.onmessage({ data: { module, bytes } });
assert.match(messages[0].error, /J6501/);
assert.equal(messages[1].output, text + "\n");
console.log("Wasm bytes at runs 10 and 180", warm, e.memory.buffer.byteLength);
