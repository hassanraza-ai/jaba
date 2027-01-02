// Drive the packaged adapter with real processes. A restart must drain the old
// child before spawning its replacement, even if Stop arrives in between.
const Adapter = require("../editors/vscode/debug");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "ژبه "));
const source = path.join(tmp, "درس.jaba");
const cli = path.resolve(process.argv[2]);
async function exercise(mode) {
  fs.copyFileSync("examples/score.jaba", source);
  if (mode === "error") fs.writeFileSync(source, 'نوم="حسن"\nوليکه(نام)\n');
  let seq = 0, stops = 0, output = "";
  const children = [];
  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      adapter.dispose();
      reject(Error("debug timeout: " + mode));
    }, 30000);
    const request = (command, args = {}) =>
      adapter.handleMessage({ type: "request", seq: ++seq, command, arguments: args });
    const adapter = new Adapter(cli, (msg) => {
      if (msg.type === "response") {
        assert.ok(msg.success, msg.message);
        if (msg.command === "initialize") assert.ok(msg.body.supportsRestartRequest);
      }
      if (msg.event === "output") output += msg.body.output;
      if (msg.event === "stopped") {
        assert.notEqual(mode, "error");
        const child = adapter.child;
        if (!children.includes(child)) children.push(child);
        assert.equal(adapter.frames[0].line, [5, 6, 5, 6][stops++]);
        if (stops === 2) {
          request("restart");
          assert.deepEqual(adapter.frames, []);
          if (mode === "cancel") request("terminate");
        } else {
          if (stops === 3) assert.ok(children[0].signalCode || children[0].exitCode !== null);
          request("continue");
        }
      }
      if (msg.event === "terminated") {
        clearTimeout(timer);
        assert.equal(adapter.child, null);
        assert.deepEqual(adapter.frames, []);
        for (const child of children) {
          assert.ok(child.signalCode || child.exitCode !== null);
          assert.throws(() => process.kill(child.pid, 0), {code: "ESRCH"});
        }
        if (mode === "error") assert.match(output, /J1001/);
        else {
          assert.equal(stops, mode === "cancel" ? 2 : 4);
          assert.equal(children.length, stops / 2);
          assert.equal(output.trim(), mode === "cancel" ? "" : "حسن — 18");
        }
        resolve();
      }
    });
    request("initialize");
    request("launch", { program: source });
    request("setBreakpoints", {source: {path: source}, breakpoints: [{line: 6}]});
    request("configurationDone");
  });
}
(async () => {
  try {
    for (const mode of ["restart", "cancel", "error"]) await exercise(mode);
    console.log("Restart, breakpoint retention, cancellation, errors and child cleanup passed");
  } finally {
    fs.rmSync(tmp, {recursive: true});
  }
})();
