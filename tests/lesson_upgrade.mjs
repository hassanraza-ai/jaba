// Run the four original static lessons from the published native archive.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { run } from "./wasm-run.mjs";

const programs = JSON.parse(
  execFileSync("python3", [
    "-c",
    `
from hashlib import file_digest
import json, sys, tarfile
with open(sys.argv[1], "rb") as stream:
    if file_digest(stream, "sha256").hexdigest() != "42c1eec9a93121457f4acc26d74852e532e88f211add136bfdd906fa91805b69":
        sys.exit("Expected the published v0.6 Linux archive")
    stream.seek(0)
    with tarfile.open(fileobj=stream) as kit:
        base = "jaba-0.6.0-linux-x86_64/examples/"
        print(json.dumps({k: kit.extractfile(base+k+".jaba").read().decode()
                          for k in ("score", "salam", "marks", "loops")}))
`,
    process.argv[2],
  ]),
);
const expected = {
  score: "حسن — 18\n",
  salam: "سلام دنيا\n",
  marks: "3\n2\n39\n",
  loops: "35\n",
};
for (const [name, output] of Object.entries(expected)) {
  const result = run(programs[name]);
  assert.equal(result.error, undefined, name);
  assert.equal(result.output, output, name);
}
console.log("All four v0.6 lessons passed in the development WebAssembly engine");
