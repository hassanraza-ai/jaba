// Launch independent real compiler processes. Stopping A must not stop B.
const Adapter = require("../editors/vscode/debug");
const assert = require("node:assert/strict");
const fs = require("node:fs"),
  os = require("node:os"),
  path = require("node:path");
const root = fs.mkdtempSync(path.join(os.tmpdir(), "ژبه "));
const file = path.join(root, "زده کړه.jaba");
fs.copyFileSync("examples/score.jaba", file);
const sessions = [];
let ready = 0,
  seq = 0;
const request = (session, command, args = {}) =>
  session.handleMessage({
    type: "request",
    command,
    seq: ++seq,
    arguments: args,
  });
const timer = setTimeout(() => {
  for (const session of sessions) session.dispose();
  throw Error("stop timed out");
}, 30000);
for (let i = 0; i < 2; i++) {
  let stdout = "";
  const session = new Adapter(process.argv[2], (msg) => {
    if (msg.type === "response") assert.ok(msg.success);
    if (msg.event === "output") stdout += msg.body.output;
    if (msg.event === "stopped" && ++ready === 2)
      request(sessions[0], "terminate");
    if (msg.event === "terminated") {
      assert.equal(ready, 2, stdout);
      if (i === 0) {
        assert.equal(stdout, "");
        assert.ok(sessions[1].child);
        request(sessions[1], "continue");
      } else {
        assert.equal(stdout.trim(), "حسن — 18");
        clearTimeout(timer);
        fs.rmSync(root, { recursive: true });
        console.log(
          "Independent sessions in a Pashto path, termination and surviving output passed",
        );
      }
    }
  });
  sessions.push(session);
  request(session, "initialize");
  request(session, "launch", { program: file });
  request(session, "configurationDone");
}
