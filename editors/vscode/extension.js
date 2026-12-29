'use strict';
const vscode = require('vscode');
const path = require('node:path');
const {LanguageClient} = require('vscode-languageclient/node');

const commands = {
  check: ['wagora'], run: ['wachalawa'], debug: ['palatana'],
  project: ['wachalawa'], test: ['wazmoya'], repl: ['tamreen']
};
let client;

async function execute(action) {
  if (!vscode.workspace.isTrusted) return;
  const doc = vscode.window.activeTextEditor?.document;
  const file = ['check', 'run', 'debug'].includes(action);
  if (file && (!doc || doc.languageId !== 'jaba' || doc.uri.scheme !== 'file')) {
    return vscode.window.showErrorMessage('لومړے د ژبې فايل پرانيزه');
  }
  const folder = doc ? vscode.workspace.getWorkspaceFolder(doc.uri) : undefined;
  const root = folder || vscode.workspace.workspaceFolders?.[0];
  if (!file && !root && action !== 'repl') {
    return vscode.window.showErrorMessage('د بنډل فولډر پرانيزه');
  }
  if (doc?.languageId === 'jaba' && doc.isDirty && !(await doc.save())) return;
  const args = [...commands[action]];
  if (file) args.push(doc.uri.fsPath);
  // Each argument stays separate even if a filename contains shell syntax.
  const cwd = file ? (folder?.uri.fsPath || path.dirname(doc.uri.fsPath)) : root?.uri.fsPath;
  const process = new vscode.ProcessExecution('jaba', args, {cwd});
  const task = new vscode.Task({type:'jaba', action}, folder || vscode.TaskScope.Workspace,
    action, 'Jaba', process);
  return vscode.tasks.executeTask(task);
}

async function activate(context) {
  if (!vscode.workspace.isTrusted) return;
  for (const action of Object.keys(commands)) {
    context.subscriptions.push(vscode.commands.registerCommand('jaba.'+action, () => execute(action)));
  }
  client = new LanguageClient('jaba', 'Jaba · ژبه', {
    command:'jaba', args:['khidmatgar']
  }, {
    documentSelector:[{scheme:'file', language:'jaba'}],
    workspaceFolder: vscode.workspace.workspaceFolders?.[0]
  });
  await client.start();
}
async function deactivate() {
  if (client?.isRunning()) await client.stop();
}
module.exports = {activate, deactivate};
