import "./wasm-memory.mjs";
// Execute the same fixtures as tests/native.py in fresh browser instances.
import { lessons } from "../playground/lessons.js";
import fs from "node:fs";
import { execFileSync } from "node:child_process";
import assert from "node:assert/strict";
import { run } from "./wasm-run.mjs";
const cases = JSON.parse(
  execFileSync("python3", ["tests/native.py", "--practice-cases"]),
);
let failed = 0;
for (const [i, [src, want]] of cases.entries()) {
  const actual = run(src);
  const ok =
    typeof want === "number"
      ? actual.error?.includes("J500" + want)
      : !actual.error && actual.output === want + "\n";
  if (!ok) {
    console.error(
      i,
      src.slice(0, 120),
      String(want).slice(0, 50),
      JSON.stringify(actual).slice(0, 160),
    );
    failed++;
  }
}
assert.equal(failed, 0);
console.log(cases.length, "native language cases passed in WebAssembly");

const pairs = JSON.parse(fs.readFileSync("tests/ownership.json", "utf8"));
for (const { name, invalid, code } of pairs) {
  const { error } = run(invalid);
  assert.ok(error?.includes(code), JSON.stringify({ name, error, code }));
}
console.log(pairs.length, "paired ownership rejections passed in WebAssembly");

// Use the same register session and expected report as the native project.
const roster = (file) =>
  fs.readFileSync("examples/roster/" + file, "utf8").replaceAll("\r\n", "\n");
const session = run(roster("src/main.jaba"), {}, roster("commands.txt"));
assert.equal(session.error, undefined);
assert.equal(session.output, roster("session.txt"));
console.log("School register session passed in WebAssembly");

const lookup = (file) =>
  fs.readFileSync("examples/lookup/" + file, "utf8").replaceAll("\r\n", "\n");
const indexed = run(lookup("src/main.jaba"));
assert.equal(indexed.error, undefined);
assert.equal(indexed.output, lookup("expected.txt"));
console.log("Typed dictionary and set project passed in WebAssembly");

const filtered = run(`راوړه لړۍ
کار_وکړه high(x: پوره شمېره) -> هو_نه
    x >= 80
keep = high
وليکه(مجموعه(لړۍ.چاڼ([0,79,80,100],keep)))
کار_وکړه enough(cut: پوره شمېره, x: پوره شمېره) -> هو_نه
    x >= cut
cut = 90
pick = کار(enough, قرض(cut))
وليکه(مجموعه(لړۍ.چاڼ([0,79,80,100],pick)))`);
assert.equal(filtered.error, undefined);
assert.equal(filtered.output, "180\n100\n");
const interrupted = run(`راوړه لړۍ
کار_وکړه divide(xs: لړۍ[پوره شمېره], n: پوره شمېره) -> پوره شمېره
    xs[0] / n
values = [12]
callback = کار(divide,انتقال(values))
وليکه(لړۍ.واړوه([3,0,4],callback)[0])`);
assert.match(interrupted.error, /J5002/);
console.log("Library filter and captured callback failure passed in WebAssembly");

const calendar = (file) =>
  fs.readFileSync("examples/calendar/" + file, "utf8").replaceAll("\r\n", "\n");
const dates = run(calendar("src/main.jaba"));
assert.equal(dates.error, undefined);
assert.equal(dates.output, calendar("expected.txt"));
console.log("Calendar, filename and mixed digits passed in WebAssembly");

const units = (file) =>
  fs.readFileSync("examples/text-units/" + file, "utf8").replaceAll("\r\n", "\n");
const sliced = run(units("src/main.jaba"));
assert.equal(sliced.error, undefined);
assert.equal(sliced.output, units("expected.txt"));
console.log("UTF-8 byte, scalar and grapheme ranges passed in WebAssembly");

const diagnostics = JSON.parse(fs.readFileSync("tests/diagnostics.json", "utf8"));
for (const { source, code, words, token, repair } of diagnostics) {
  const { error } = run(source);
  for (const text of [code, ...words, "«" + token + "»", "مرسته"]) {
    assert.ok(error?.includes(text), JSON.stringify({ source, error, text }));
  }
  assert.equal(run(repair).error, undefined, repair);
}
console.log(diagnostics.length, "diagnostics and repairs passed in WebAssembly");

// Solve each challenge with the edit suggested by its hint.
const examples = JSON.parse(fs.readFileSync("dist/playground/examples.json"));
const edits = {
  score: ["۱۶", "۱۸"],
  salam: ["دنيا", "حسن"],
  marks: ["12]", "12، 12]"],
  loops: ["< 15", "< 10"],
  decimals: ["کړه(3)", "کړه(4)"],
  traffic: ["څراغ(رنګ.شين)", "څراغ(رنګ.سور)"],
  event: ["نمبر = 7", "نمبر = 9"],
  loans: ["عمر", "علي"],
  collections: ["عمر", "حسن"],
  traits: ["عمر", "علي"],
  stats: ["15، 12]", "15، 15]"],
};
for (const [name, lesson] of Object.entries(lessons)) {
  if (name === "blank") continue;
  let src = examples[name],
    [, , , , target, stdin = "", files = {}] = lesson;
  if (name === "read") stdin = "عمر";
  else if (name === "register") files = { "register.txt": "حسن\nعمر\n" };
  else if (name === "report")
    files = { "scores.csv": files["scores.csv"].replace("12", "18") };
  else if (name === "school")
    files = { "حساب.jaba": examples.module.replace("20", "25") };
  else src = src.replace(...edits[name]);
  const result = run(src, files, stdin);
  assert.equal(result.error, undefined, name);
  assert.equal(result.output.trimEnd(), target, name);
}
console.log("All exercise solutions reached their targets");

const differential = JSON.parse(
  execFileSync("python3", ["tests/differential.py", "--json"]),
);
for (const [src, output, code] of differential) {
  const answer = run(src);
  if (code) assert.ok(answer.error?.includes(code), [src, answer.error, code]);
  else assert.equal(answer.error, undefined, src);
  assert.equal(answer.output, output, src);
}
console.log("240 constant/runtime pairs and 9 faults passed in WebAssembly");

// A host directory is outside the virtual file list. Preserve checked recovery.
const listing = run(`راوړه فايل
وګوره فايل.فهرست("outside")
    کامياب(xs)
        وليکه(اوږدوالے(xs))
    غلطي(e)
        وليکه(e)
وليکه(۷)`);
assert.equal(listing.error, undefined);
assert.equal(listing.output, "د تمرين د فايلونو لپاره . وليکه\n7\n");

// Count UTF-8 bytes at the WebAssembly boundary as well as in the editor.
const small = "وليکه(۱)";
const dataFiles = n => Object.fromEntries(Array.from({ length: n }, (_, i) => [i + ".txt", ""]));
const inputLimit = "ب".repeat(32768);
const projectLimit = "a".repeat(65536 - Buffer.byteLength(small));
assert.equal(run(small, dataFiles(31), inputLimit).output, "1\n");
assert.equal(run(small, { "a.txt": projectLimit }).output, "1\n");
for (const result of [
  run(small, dataFiles(32)),
  run(small, {}, inputLimit + "x"),
  run(small, { "a.txt": projectLimit + "x" }),
  run(small, { "a.txt": null }),
  run(small, {}, 7),
  run(small, {}, "", "format"),
]) {
  assert.match(result.error, /J6501/);
}
assert.equal(run(small).output, "1\n");
console.log("Worker project, input, file-count boundaries and recovery passed");
