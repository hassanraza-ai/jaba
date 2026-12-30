"use strict";
const vscode = require("vscode");
const { workspace: ws, window: win } = vscode;
const path = require("node:path");
const { execFile } = require("node:child_process");
const { LanguageClient } = require("vscode-languageclient/node");
const { project, compiler } = require("./paths");
const commands = {
  check: ["wagora"],
  run: ["wachalawa"],
  debug: ["palatana"],
  build: ["jor", "kra"],
  project: ["wachalawa"],
  test: ["wazmoya"],
  docs: ["sanaduna"],
  repl: ["tamreen"],
};
let client,
  lastError = "",
  binary;
function context() {
  const doc = win.activeTextEditor?.document;
  const file =
    doc?.languageId === "jaba" && doc.uri.scheme === "file"
      ? doc.uri.fsPath
      : undefined;
  const folder = doc
    ? ws.getWorkspaceFolder(doc.uri)
    : ws.workspaceFolders?.[0];
  const root = file ? project(file, folder?.uri.fsPath) : folder?.uri.fsPath;
  return { doc, file, folder, root };
}
async function execute(action) {
  if (!ws.isTrusted || !binary)
    return win.showErrorMessage(
      "Check the trusted compiler with Jaba: Show compiler and project",
    );
  const { doc, file, folder, root } = context();
  const single = ["check", "run", "debug", "build"].includes(action);
  if (single && !file) return win.showErrorMessage("لومړے د ژبې فايل پرانيزه");
  if (!single && !root && action !== "repl")
    return win.showErrorMessage("د بنډل فولډر پرانيزه");
  const cwd = root || (file ? path.dirname(file) : undefined);
  const args = [...commands[action]];
  if (single) args.push(file);
  const dirty = ws.textDocuments.filter(
    (d) =>
      d.isDirty &&
      d.uri.scheme === "file" &&
      (single
        ? d === doc
        : action !== "repl" &&
          root &&
          d.uri.fsPath.startsWith(root + path.sep) &&
          /\.jaba$|jaba\.toml$/.test(d.uri.fsPath)),
  );
  if (dirty.length) {
    if (
      (await win.showWarningMessage(
        "Save before " +
          action +
          "? " +
          dirty.map((d) => d.fileName).join(", "),
        { modal: true },
        "Save and proceed",
      )) !== "Save and proceed"
    )
      return;
    for (const d of dirty) if (!(await d.save())) return;
  }
  const task = new vscode.Task(
    { type: "jaba", action },
    folder || vscode.TaskScope.Workspace,
    action,
    "Jaba",
    new vscode.ProcessExecution(binary, args, { cwd }),
    ["$jaba"],
  );
  task.detail = JSON.stringify({ cwd, command: binary, args });
  return vscode.tasks.executeTask(task);
}
async function start() {
  if (client?.isRunning()) await client.stop();
  binary = compiler(ws.getConfiguration("jaba").get("compilerPath"));
  lastError = "";
  if (!binary) {
    lastError =
      "Compiler missing. Set jaba.compilerPath and restart the server.";
    return win.showWarningMessage(lastError);
  }
  client = new LanguageClient(
    "jaba",
    "Jaba · ژبه",
    { command: binary, args: ["khidmatgar"] },
    { documentSelector: [{ scheme: "file", language: "jaba" }] },
  );
  try {
    await client.start();
  } catch (e) {
    lastError = e.message;
    win.showErrorMessage(lastError);
  }
}
async function activate(ctx) {
  if (!ws.isTrusted) return;
  const register = (name, f) =>
    ctx.subscriptions.push(vscode.commands.registerCommand("jaba." + name, f));
  for (const name of Object.keys(commands)) register(name, () => execute(name));
  register("restart", start);
  register("welcome", async () => {
    const mode = await win.showQuickPick(
      [
        "پښتو · Direct Pashto",
        "Roman · walika → وليکه",
        "Dictionary · Search words",
        "Terminal · jaba walika",
      ],
      { placeHolder: "Type Pashto in Jaba" },
    );
    if (!mode) return;
    if (mode.startsWith("Dictionary"))
      return vscode.commands.executeCommand("jaba.words");
    win.showInformationMessage(
      mode.startsWith("Roman")
        ? "Type walika, invoke completion and accept وليکه. Try jb_ka for a block. Escape cancels."
        : mode.startsWith("Terminal")
          ? "Run jaba walika salam.jaba and press Tab after each word."
          : 'Save a UTF-8 file ending in .jaba and type وليکه("سلام"). Use Jaba: Run file.',
    );
  });
  if (!ctx.globalState.get("introduced")) {
    await ctx.globalState.update("introduced", true);
    win
      .showInformationMessage(
        "Jaba · Write Pashto directly or use a Latin keyboard.",
        "Show typing guide",
      )
      .then((x) => {
        if (x) vscode.commands.executeCommand("jaba.welcome");
      });
  }
  register("stop", async () => {
    const tasks = vscode.tasks.taskExecutions.filter(
      (x) => x.task.definition.type === "jaba",
    );
    const selected =
      tasks.length === 1
        ? tasks[0]
        : (
            await win.showQuickPick(
              tasks.map((t) => ({
                label: t.task.name,
                description: t.task.execution?.options?.cwd,
                t,
              })),
            )
          )?.t;
    selected?.terminate();
  });
  register("status", () => {
    const { root } = context();
    if (!binary) return win.showWarningMessage(lastError);
    execFile(binary, ["--version"], { timeout: 3000 }, (e, v) =>
      win.showInformationMessage(
        [
          binary,
          v.trim(),
          root || "Single file",
          client?.isRunning() ? "LSP online" : "LSP offline",
          Object.keys(client?.initializeResult?.capabilities || {}).join(", "),
          lastError || e?.message,
        ]
          .filter(Boolean)
          .join(" · "),
      ),
    );
  });
  register("words", async () => {
    const ed = win.activeTextEditor;
    if (ed?.document.languageId !== "jaba" || ed.selections.length !== 1)
      return;
    const version = ed.document.version;
    const item = await win.showQuickPick(
      require("./words.json").map(([key, word, meaning]) => ({
        detail: meaning,
        label: key,
        description: word,
      })),
      {
        matchOnDescription: true,
        matchOnDetail: true,
        placeHolder: "Roman Pashto · پښتو",
      },
    );
    if (item && ed === win.activeTextEditor && version === ed.document.version)
      await ed.edit((e) => e.replace(ed.selection, item.description));
  });
  const order = vscode.window.createOutputChannel("Jaba · Logical order");
  ctx.subscriptions.push(order);
  register("order", () => {
    const ed = win.activeTextEditor;
    if (!ed) return;
    const s = ed.selection.isEmpty
      ? ed.document.lineAt(ed.selection.active).text
      : ed.document.getText(ed.selection);
    order.clear();
    order.appendLine(
      [...s.slice(0, 4096)]
        .map(
          (c, i) =>
            i +
            " U+" +
            c.codePointAt(0).toString(16).toUpperCase().padStart(4, "0") +
            " " +
            (/\p{C}/u.test(c) ? "[control]" : c),
        )
        .join("\n"),
    );
    order.show(true);
  });
  ctx.subscriptions.push(
    vscode.debug.registerDebugAdapterDescriptorFactory("jaba", {
      createDebugAdapterDescriptor() {
        if (!ws.isTrusted || !binary)
          throw new Error("Set a trusted compiler first");
        const events = new vscode.EventEmitter();
        const adapter = new (require("./debug"))(binary, (m) => events.fire(m));
        adapter.onDidSendMessage = events.event;
        return new vscode.DebugAdapterInlineImplementation(adapter);
      },
    }),
  );
  ctx.subscriptions.push(
    vscode.debug.registerDebugConfigurationProvider("jaba", {
      async resolveDebugConfigurationWithSubstitutedVariables(folder, config) {
        if (!config.program || !ws.isTrusted) return;
        const dirty = ws.textDocuments.filter(
          (d) =>
            d.isDirty &&
            (d.fileName === config.program ||
              (config.projectRoot &&
                d.fileName.startsWith(config.projectRoot + path.sep) &&
                d.languageId === "jaba")),
        );
        if (
          dirty.length &&
          (await win.showWarningMessage(
            "Save edited Jaba files before debugging?",
            { modal: true },
            "Save and debug",
          )) !== "Save and debug"
        )
          return;
        for (const d of dirty) if (!(await d.save())) return;
        return config;
      },
    }),
  );
  await start();
}
async function deactivate() {
  if (client?.isRunning()) await client.stop();
}
module.exports = { activate, deactivate };
