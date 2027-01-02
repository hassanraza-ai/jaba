import fs from "node:fs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { run } from "./wasm-run.mjs";

const matrix = JSON.parse(fs.readFileSync("dist/playground/catalog.json", "utf8"));
const { programs, diagnostics, paired } = JSON.parse(
  process.argv[2] ? fs.readFileSync(process.argv[2], "utf8") : execFileSync("python3", ["tests/matrix.py", "target/release/jaba"], {
    maxBuffer: 4 * 1024 * 1024,
  }),
);
assert.equal(matrix.schema, 1);
assert.equal(diagnostics.length, matrix.entries.length);
for (const { name, text, output } of programs) {
  const actual = run(text, {}, "مريم\n");
  assert.equal(actual.error, undefined, name + " " + actual.error);
  assert.equal(actual.output, output, name);
}
for (const { text, error } of diagnostics) {
  const actual = run(text, {}, "", "diagnostics");
  assert.ok(actual.diagnostics?.length, text + JSON.stringify(actual));
  const first = JSON.parse(actual.diagnostics[0]);
  for (const key of ["code", "start", "end", "line", "column"]) {
    assert.equal(first[key], error[key], text + " " + key);
  }
}
const count = (name) =>
  matrix.entries.filter((item) => item.capability === name).length;
console.log(
  diagnostics.length, "catalog diagnostic spans passed.",
  count("shared"), "shared,", count("virtual"), "virtual,",
  count("native"), "native requirements.",
);

for (const { text, diagnostic, fault, output } of paired) {
  if (diagnostic) {
    const { diagnostics } = run(text, {}, "", "diagnostics");
    const actual = JSON.parse(diagnostics[0]);
    for (const key of ["code", "message", "start", "end", "line", "column", "suggestions"]) {
      assert.deepEqual(actual[key], diagnostic[key], text + " " + key);
    }
    assert.ok(diagnostic.path.endsWith(actual.path), text);
  } else {
    const result = run(text);
    assert.equal(result.output, output, text);
    if (!fault) assert.equal(result.error, undefined, text);
    else {
      const [, line, col, code] = result.error.match(/main\.jaba:(\d+):(\d+) (J\d+)/);
      assert.deepEqual([+line, +col, code], fault, text);
    }
  }
}
console.log(paired.length, "paired programs, diagnostics and fault locations passed");
