"use strict";
// The inline Debug Adapter Protocol endpoint speaks the private line protocol
// only to a trusted Jaba process. Source and breakpoint paths stay as data.
const { spawn } = require("node:child_process");
const readline = require("node:readline");
const path = require("node:path");
class Adapter {
  constructor(binary, send) {
    this.binary = binary;
    this.send = send;
    this.seq = 0;
    this.frames = [];
    this.points = new Map();
  }
  event(event, body = {}) {
    this.send({ seq: ++this.seq, type: "event", event, body });
  }
  handleMessage(m) {
    if (m.type !== "request") return;
    const a = m.arguments || {};
    const reply = (body = {}, success = true, message) =>
      this.send({
        type: "response",
        seq: ++this.seq,
        command: m.command,
        request_seq: m.seq,
        success,
        body,
        message,
      });
    switch (m.command) {
      case "initialize":
        reply({
          supportsConfigurationDoneRequest: true,
          supportsTerminateRequest: true,
          supportsRestartRequest: true,
        });
        break;
      case "launch":
        if (
          !this.binary ||
          !a.program?.endsWith(".jaba") ||
          !path.isAbsolute(a.program) ||
          this.config
        )
          return reply(
            {},
            false,
            "Select an absolute Jaba source path and a compiler.",
          );
        this.config = a;
        reply();
        this.event("initialized");
        break;
      case "setBreakpoints": {
        const file = a.source.path;
        const lines = (a.breakpoints || []).map((b) => b.line);
        this.points.set(file, lines);
        reply({ breakpoints: lines.map((line) => ({ line, verified: true })) });
        break;
      }
      case "configurationDone":
        reply();
        this.launch();
        break;
      case "threads":
        reply({ threads: [{ id: 1, name: "شروع" }] });
        break;
      case "stackTrace": {
        const stackFrames = this.frames.map((f, i) => ({
          id: i + 1,
          name: path.basename(f.file) + " · " + f.line,
          line: f.line,
          column: 1,
          source: { path: path.resolve(this.cwd, f.file) },
        }));
        reply({ stackFrames, totalFrames: stackFrames.length });
        break;
      }
      case "scopes":
        reply({
          scopes: [
            {
              name: "Locals · نومونه",
              variablesReference: a.frameId,
              expensive: false,
            },
          ],
        });
        break;
      case "variables":
        reply({
          variables: Object.entries(
            this.frames[a.variablesReference - 1]?.locals || {},
          ).map(([name, value]) => ({ name, value, variablesReference: 0 })),
        });
        break;
      case "stepIn":
      case "stepOut":
      case "next":
      case "continue":
        if (!this.frames.length)
          return reply({}, false, "Program is not paused.");
        reply({ allThreadsContinued: true });
        this.resume(m.command);
        break;
      case "restart":
        if (!this.child || this.stopping)
          return reply({}, false, "No active Jaba program.");
        // Keep the trusted launch configuration and current breakpoints.
        this.restarting = true;
        this.stop();
        reply();
        break;
      case "disconnect":
      case "terminate":
        reply();
        this.dispose();
        break;
      default:
        reply({}, false, "Unsupported Jaba debug request");
    }
  }
  resume(command) {
    const breaks = [...this.points].flatMap(([file, lines]) =>
      lines.map((n) => [file, n]),
    );
    this.frames = [];
    this.child.stdin.write(JSON.stringify({ command, breaks }) + "\n");
  }
  launch() {
    if (this.child || !this.config || this.disposed) return;
    const a = this.config;
    this.cwd = a.projectRoot || path.dirname(a.program);
    const child = (this.child = spawn(
      this.binary,
      ["palatana", ...(a.projectRoot ? [] : [a.program])],
      {
        cwd: this.cwd,
        env: { ...process.env, JABA_DEBUG_PROTOCOL: "1" },
        detached: process.platform !== "win32",
      },
    ));
    const output = (category, output) =>
      this.event("output", { category, output });
    child.on("error", (e) => output("stderr", e.message + "\n"));
    child.stdin.on("error", (e) => output("stderr", e.message + "\n"));
    child.stdout.setEncoding("utf8").on("data", (s) => output("stdout", s));
    readline.createInterface({ input: child.stderr }).on("line", (s) => {
      if (this.stopping) return;
      if (s.startsWith("@jaba ")) {
        let msg;
        try {
          msg = JSON.parse(s.slice(6));
        } catch {}
        if (Array.isArray(msg?.frames)) {
          this.frames = msg.frames.filter(Boolean).reverse();
          if (
            msg.reason === "entry" &&
            a.stopOnEntry === false &&
            !this.points.get(a.program)?.includes(this.frames[0]?.line)
          )
            return this.resume("continue");
          return this.event("stopped", {
            reason: msg.reason,
            threadId: 1,
            allThreadsStopped: true,
          });
        }
      }
      output("stderr", s + "\n");
    });
    child.on("close", (code) => {
      this.child = null;
      this.frames = [];
      this.stopping = false;
      if (this.restarting) {
        this.restarting = false;
        return this.launch();
      }
      this.event("exited", { exitCode: code ?? 1 });
      this.event("terminated");
    });
  }
  dispose() {
    this.disposed = true;
    this.restarting = false;
    this.stop();
  }
  stop() {
    const child = this.child;
    const id = child?.pid;
    this.frames = [];
    if (!id || this.stopping) return;
    this.stopping = true;
    if (process.platform === "win32")
      spawn(
        path.join(process.env.SystemRoot, "System32", "taskkill.exe"),
        ["/PID", String(id), "/T", "/F"],
        { windowsHide: true },
      ).on("error", () => child.kill());
    else
      try {
        process.kill(-id, "SIGTERM");
      } catch {}
  }
}
module.exports = Adapter;
