"use strict";
// Launched by VS Code with a fresh workspace containing a saved typo.
const vscode = require("vscode");
const assert = require("node:assert/strict");
const fs = require("node:fs");
// Exercise the real inline debug adapter through the host's DAP transport.
async function debugSchool(folder, root, program) {
  const output = [];
  const stopped = [];
  let finish, fail, timer;
  const done = new Promise((resolve, reject) => {
    finish = resolve;
    fail = reject;
  });
  const tracker = vscode.debug.registerDebugAdapterTrackerFactory("jaba", {
    createDebugAdapterTracker(session) {
      return {
        onDidSendMessage(m) {
          if (m.type !== "event") return;
          if (m.event === "output") output.push(m.body.output);
          if (m.event === "terminated") finish();
          if (m.event === "stopped") {
            (async () => {
              const { stackFrames } = await session.customRequest(
                "stackTrace",
                { threadId: 1 },
              );
              stopped.push(stackFrames[0].line);
              if (stopped.length === 2) {
                assert.equal(
                  stackFrames[0].source.path,
                  vscode.Uri.joinPath(root, "src", "حساب.jaba").fsPath,
                );
                const { variables } = await session.customRequest("variables", {
                  variablesReference: 1,
                });
                assert.equal(variables[0].value, "16");
              }
              await session.customRequest(
                stopped.length === 1 ? "stepIn" : "continue",
                { threadId: 1 },
              );
            })().catch(fail);
          }
        },
      };
    },
  });
  try {
    timer = setTimeout(
      () => fail(Error("School debug timeout " + output.join(""))),
      25000,
    );
    const launched = await vscode.debug.startDebugging(folder, {
      name: "Jaba school",
      type: "jaba",
      request: "launch",
      program: program.fsPath,
      projectRoot: root.fsPath,
      stopOnEntry: true,
    });
    assert.ok(launched);
    await done;
    assert.deepEqual(stopped, [3, 8]);
    assert.equal(output.join("").trim(), "18\n20");
  } finally {
    clearTimeout(timer);
    tracker.dispose();
  }
}
// X11 input is restricted to the throwaway xvfb-run display in offline CI.
// Do not send test keystrokes to a developer's desktop.
async function keyboardTest(ed, replace) {
  if (process.env.JABA_TEST_XVFB !== "1") return;
  const { execFileSync } = require("node:child_process");
  const x = (...args) =>
    execFileSync("xdotool", args, { timeout: 3000, encoding: "utf8" }).trim();
  const pause = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const doc = ed.document;
  const ids = x("search", "--onlyvisible", "--name", "زده کړه.jaba").split(
    "\n",
  );
  assert.equal(ids.length, 1);
  x("windowfocus", "--sync", ids[0]);
  const key = async (name) => {
    assert.equal(x("getwindowfocus"), ids[0]);
    x("key", "--clearmodifiers", name);
    await pause(180);
  };
  await replace("walika # walika");
  ed.selection = new vscode.Selection(0, 6, 0, 6);
  await vscode.commands.executeCommand(
    "workbench.action.focusActiveEditorGroup",
  );
  await pause(300);
  await key("ctrl+space");
  await pause(600);
  await key("Escape");
  assert.equal(doc.getText(), "walika # walika");
  await key("ctrl+space");
  await pause(600);
  await key("Tab");
  assert.equal(doc.getText(), "وليکه # walika");
  await key("ctrl+z");
  assert.equal(doc.getText(), "walika # walika");
  await replace("");
  ed.selection = new vscode.Selection(0, 0, 0, 0);
  await pause(300);
  await key("Tab");
  assert.equal(doc.getText(), "    ");
  console.log("Keyboard completion, Escape, one Undo and ordinary Tab passed");
}
exports.run = async function () {
  const uri = vscode.Uri.joinPath(
    vscode.workspace.workspaceFolders[0].uri,
    "زده کړه.jaba",
  );
  const doc = await vscode.workspace.openTextDocument(uri);
  await vscode.window.showTextDocument(doc);
  assert.equal(doc.languageId, "jaba");
  assert.equal(
    vscode.window.activeColorTheme.kind,
    vscode.ColorThemeKind.HighContrast,
  );
  const editorSettings = vscode.workspace.getConfiguration("editor", doc.uri);
  assert.equal(editorSettings.get("fontSize"), 26);
  assert.equal(editorSettings.get("accessibilitySupport"), "on");
  const extension = vscode.extensions.getExtension("hassanraza-ai.jaba-pashto");
  assert.ok(extension);
  await extension.activate();
  for (
    let n = 0;
    n < 100 && !vscode.languages.getDiagnostics(uri).length;
    n++
  ) {
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  const [error] = vscode.languages.getDiagnostics(uri);
  assert.equal(error?.code, "J1001");
  const cliError = JSON.parse(process.env.JABA_TEST_DIAGNOSTIC);
  assert.equal(error.code, cliError.code);
  const byteOffset = (position) =>
    Buffer.byteLength(doc.getText().slice(0, doc.offsetAt(position)));
  assert.equal(byteOffset(error.range.start), cliError.start);
  assert.equal(byteOffset(error.range.end), cliError.end);
  const position = new vscode.Position(1, 6);
  const choices = await vscode.commands.executeCommand(
    "vscode.executeCompletionItemProvider",
    uri,
    position,
  );
  assert.ok(
    choices.items.some((x) => x.label === "وليکه" && x.detail === "walika"),
  );
  const edits = await vscode.commands.executeCommand(
    "vscode.executeFormatDocumentProvider",
    uri,
    { tabSize: 4, insertSpaces: true },
  );
  // The editor can split a full-document replacement into minimal edits.
  let formatted = doc.getText();
  for (const edit of edits
    .slice()
    .sort((a, b) => b.range.start.compareTo(a.range.start))) {
    formatted =
      formatted.slice(0, doc.offsetAt(edit.range.start)) +
      edit.newText +
      formatted.slice(doc.offsetAt(edit.range.end));
  }
  assert.equal(formatted, 'نوم = "حسن"\nوليکه(نام)\n');
  assert.deepEqual(Buffer.from(formatted), fs.readFileSync(process.env.JABA_TEST_FORMAT));
  const commands = await vscode.commands.getCommands();
  for (const name of ["test", "run", "check", "project", "debug", "repl"])
    assert.ok(commands.includes("jaba." + name));
  assert.equal(fs.readFileSync(uri.fsPath, "utf8"), doc.getText());
  for (const name of [
    "status",
    "words",
    "order",
    "build",
    "stop",
    "docs",
    "restart",
    "welcome",
  ])
    assert.ok(commands.includes("jaba." + name));
  // Register before launching so even a very fast failure is observed.
  async function task(action, stop = false) {
    const events = [];
    let finish;
    const ended = new Promise((resolve) => (finish = resolve));
    const listener = vscode.tasks.onDidEndTaskProcess((event) => {
      if (event.execution.task.definition.action === action) finish(event);
    });
    const started = vscode.tasks.onDidStartTaskProcess((event) => {
      if (event.execution.task.definition.action === action) events.push(event);
    });
    let timer;
    try {
      await vscode.commands.executeCommand("jaba." + action);
      if (stop) {
        for (let n = 0; n < 100 && !events.length; n++)
          await new Promise((resolve) => setTimeout(resolve, 50));
        assert.equal(events.length, 1);
        assert.ok(
          vscode.tasks.taskExecutions.some(
            (t) => t.task.definition.action === action,
          ),
        );
        await vscode.commands.executeCommand("jaba.stop");
      }
      const event = await Promise.race([
        ended,
        new Promise((_, reject) => {
          timer = setTimeout(
            () => reject(Error(action + " did not exit")),
            12000,
          );
        }),
      ]);
      assert.equal(events.length, 1);
      assert.equal(fs.realpathSync(event.execution.task.execution.process), process.env.JABA_TEST_CLI);
      return event.exitCode;
    } finally {
      clearTimeout(timer);
      listener.dispose();
      started.dispose();
    }
  }
  assert.ok((await task("check")) > 0);
  await vscode.window.showTextDocument(doc);
  assert.ok((await task("build")) > 0);
  const buildProblem = () =>
    vscode.languages
      .getDiagnostics(uri)
      .find((d) => d.source === "Jaba" && d.code === "J1001");
  for (let n = 0; n < 50 && !buildProblem(); n++)
    await new Promise((resolve) => setTimeout(resolve, 100));
  assert.equal(
    buildProblem()?.range.start.line,
    1,
    JSON.stringify(vscode.languages.getDiagnostics(uri)),
  );
  assert.equal(buildProblem().range.start.character, 6);
  await vscode.window.showTextDocument(doc);
  const original = doc.getText();
  const ed = vscode.window.activeTextEditor;
  const replace = async (s) =>
    ed.edit((e) =>
      e.replace(
        new vscode.Range(
          doc.positionAt(0),
          doc.positionAt(doc.getText().length),
        ),
        s,
      ),
    );
  // Exercise the real providers and undo stack on an unsaved document.
  const fixes = await vscode.commands.executeCommand(
    "vscode.executeCodeActionProvider", uri, error.range,
  );
  const fix = fixes.find((item) => item.edit);
  assert.ok(fix && await vscode.workspace.applyEdit(fix.edit));
  const repaired = original.replace("نام", "نوم");
  assert.equal(doc.getText(), repaired);
  const [definition] = await vscode.commands.executeCommand(
    "vscode.executeDefinitionProvider", uri, position.translate(0, 1),
  );
  assert.equal((definition.uri || definition.targetUri).fsPath, uri.fsPath);
  assert.equal((definition.range || definition.targetRange).start.line, 0);
  const rename = await vscode.commands.executeCommand(
    "vscode.executeDocumentRenameProvider", uri, position.translate(0, 1), "بل",
  );
  assert.ok(await vscode.workspace.applyEdit(rename));
  assert.equal(doc.getText(), repaired.replaceAll("نوم", "بل"));
  await vscode.commands.executeCommand("undo");
  assert.equal(doc.getText(), repaired);
  await vscode.commands.executeCommand("undo");
  assert.equal(doc.getText(), original);
  assert.equal(fs.readFileSync(uri.fsPath, "utf8"), original);
  console.log("CLI byte parity, repair, definition, rename and undo passed");
  await keyboardTest(ed, replace);
  const mixed = fs.readFileSync(
    require("node:path").join(__dirname, "editor-input.jaba"),
    "utf8",
  );
  // Use the packaged picker callback with real host selections and undo.
  // Simulate the choice only, keeping tests independent of menu animation.
  const insertWord = require(extension.extensionPath + "/dictionary.js");
  const selectionText = 'ka("👋 ka") # ka';
  await replace(selectionText);
  ed.selections = [
    new vscode.Selection(0, 0, 0, 2),
    new vscode.Selection(0, 7, 0, 9),
  ];
  const picker = {
    activeTextEditor: ed,
    showQuickPick: async (items) => items.find((x) => x.label === "ka"),
  };
  await insertWord({ ...picker, showQuickPick: async () => undefined });
  assert.equal(doc.getText(), selectionText);
  assert.ok(await insertWord(picker));
  assert.equal(doc.getText(), 'که("👋 که") # ka');
  await vscode.commands.executeCommand("undo");
  assert.equal(doc.getText(), selectionText);
  await insertWord({
    ...picker,
    showQuickPick: async (items) => {
      ed.selections = [new vscode.Selection(0, 0, 0, 0)];
      return items[0];
    },
  });
  assert.equal(doc.getText(), selectionText);
  await replace(mixed);
  assert.equal(doc.getText(), mixed);
  for (const where of [new vscode.Position(0, 9), new vscode.Position(1, 21)]) {
    const literal = await vscode.commands.executeCommand(
      "vscode.executeCompletionItemProvider",
      uri,
      where,
    );
    assert.ok(!literal.items.some((x) => x.detail === "walika"));
  }
  await replace("walika");
  const roman = await vscode.commands.executeCommand(
    "vscode.executeCompletionItemProvider",
    uri,
    new vscode.Position(0, 6),
  );
  const print = roman.items.find((i) => i.detail === "walika");
  assert.ok(print);
  await ed.edit((e) =>
    e.replace(new vscode.Range(0, 0, 0, 6), print.insertText || print.label),
  );
  assert.equal(doc.getText(), "وليکه");
  await vscode.commands.executeCommand("undo");
  assert.equal(doc.getText(), "walika");
  await replace(mixed);
  assert.ok(await doc.save());
  await vscode.commands.executeCommand("workbench.action.closeActiveEditor");
  const reopened = await vscode.workspace.openTextDocument(uri);
  assert.equal(reopened.getText(), mixed);
  await vscode.window.showTextDocument(reopened);
  await vscode.commands.executeCommand("jaba.restart");
  assert.equal(fs.readFileSync(uri.fsPath, "utf8"), mixed);
  assert.notEqual(original, mixed);
  assert.equal(await task("check"), 0);
  await vscode.window.showTextDocument(reopened);
  await task("repl", true);
  const folder = vscode.workspace.workspaceFolders[0];
  const school = vscode.Uri.joinPath(folder.uri, "زده کړه");
  const main = vscode.Uri.joinPath(school, "src", "main.jaba");
  await vscode.window.showTextDocument(
    await vscode.workspace.openTextDocument(main),
  );
  for (const action of ["project", "test", "docs"]) {
    await vscode.window.showTextDocument(
      await vscode.workspace.openTextDocument(main),
    );
    assert.equal(await task(action), 0);
  }
  assert.ok(
    fs.existsSync(vscode.Uri.joinPath(school, "jaba-api", "index.html").fsPath),
  );
  await debugSchool(folder, school, main);
  console.log(
    "Jaba VSIX, multi-cursor undo, build diagnostics, task exit codes, REPL stop, tests, docs and project debugging passed",
  );
};
