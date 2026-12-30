const Adapter = require("../editors/vscode/debug");
const path = require("node:path"),
  assert = require("node:assert/strict");
const project = process.argv.includes("--project");
const root = path.resolve("examples/school");
const file = project
  ? path.join(root, "src/main.jaba")
  : path.resolve("examples/score.jaba");
let seq = 0,
  stops = 0,
  out = "",
  response;
const timer = setTimeout(() => {
  adapter.dispose();
  throw Error("debug timeout");
}, 30000);
const adapter = new Adapter(process.argv[2], (msg) => {
  if (msg.type === "response") {
    assert.ok(msg.success);
    response = msg.body;
    return;
  }
  if (msg.event === "output") out += msg.body.output;
  if (msg.event === "stopped") {
    const stack = request("stackTrace").stackFrames;
    if (project) {
      assert.equal(stack[0].line, [3, 8, 4, 10, 4][stops]);
      if (stops === 1) {
        assert.equal(stack[0].source.path, path.join(root, "src/حساب.jaba"));
        assert.equal(
          request("variables", { variablesReference: 1 }).variables[0].value,
          "16",
        );
        request("setBreakpoints", {
          source: { path: stack[0].source.path },
          breakpoints: [],
        });
      }
      request(["continue", "stepIn", "stepOut", "next", "continue"][stops++]);
      return;
    }
    assert.equal(stack[0].line, [5, 6, 3, 7][stops]);
    if (stops === 1)
      assert.equal(
        request("variables", { variablesReference: 1 }).variables[0].value,
        "حسن",
      );
    if (stops === 2) assert.equal(stack.length, 2);
    request(["continue", "stepIn", "stepOut", "continue"][stops++]);
  }
  if (msg.event === "terminated") {
    clearTimeout(timer);
    assert.equal(stops, project ? 5 : 4, out);
    assert.equal(out.trim(), project ? "18\n20" : "حسن — 18");
    console.log(
      "DAP entry, breakpoint, locals, nested step, return and output passed",
    );
  }
});
function request(command, args = {}) {
  adapter.handleMessage({
    seq: ++seq,
    type: "request",
    command,
    arguments: args,
  });
  return response;
}
request("initialize");
request("launch", { program: file, projectRoot: project ? root : undefined });
request("setBreakpoints", {
  source: { path: project ? path.join(root, "src/حساب.jaba") : file },
  breakpoints: [{ line: project ? 8 : 6 }],
});
request("configurationDone");
