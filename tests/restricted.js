// Installed only in the test profile, independently of the Jaba extension.
const vscode = require("vscode");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const path = require("node:path");

exports.activate = async () => {
  const report = process.env.JABA_TRUST_REPORT;
  try {
    assert.equal(vscode.workspace.isTrusted, false);
    const folder = vscode.workspace.workspaceFolders[0].uri;
    const file = vscode.Uri.joinPath(folder, "زده کړه.jaba");
    const doc = await vscode.workspace.openTextDocument(file);
    const editor = await vscode.window.showTextDocument(doc);
    assert.equal(doc.getText(), "نوم");
    assert.ok(
      await editor.edit((b) => b.insert(doc.positionAt(3), ' = "حسن"')),
    );
    assert.ok(await doc.save());
    assert.equal(fs.readFileSync(file.fsPath, "utf8"), 'نوم = "حسن"');
    assert.equal(vscode.workspace.isTrusted, false);
    const extension = vscode.extensions.getExtension(
      "hassanraza-ai.jaba-pashto",
    );
    assert.ok(!extension?.isActive);
    const commands = await vscode.commands.getCommands();
    assert.ok(!commands.includes("jaba.run"));
    assert.ok(!fs.existsSync(path.join(path.dirname(report), "started")));
    fs.writeFileSync(report, "Restricted editing passed\n");
  } catch (err) {
    fs.writeFileSync(report, String(err.stack));
  }
  await vscode.commands.executeCommand("workbench.action.closeWindow");
};
