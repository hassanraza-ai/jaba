'use strict';
// Launched by VS Code with a fresh workspace containing a saved typo.
const vscode = require('vscode');
const assert = require('node:assert/strict');
const fs = require('node:fs');
exports.run = async function () {
  const uri = vscode.Uri.joinPath(vscode.workspace.workspaceFolders[0].uri,'زده کړه.jaba');
  const doc = await vscode.workspace.openTextDocument(uri);
  await vscode.window.showTextDocument(doc);
  assert.equal(doc.languageId,'jaba');
  const extension=vscode.extensions.getExtension('hassanraza-ai.jaba-pashto');
  assert.ok(extension);
  await extension.activate();
  for(let n=0;n<100 && !vscode.languages.getDiagnostics(uri).length;n++) {
    await new Promise(resolve=>setTimeout(resolve,100));
  }
  const [error]=vscode.languages.getDiagnostics(uri);
  assert.equal(error?.code,'J1001');
  const position = new vscode.Position(1,6);
  const choices=await vscode.commands.executeCommand('vscode.executeCompletionItemProvider',uri,position);
  assert.ok(choices.items.some(x=>x.label==='وليکه' && x.detail==='walika'));
  const edits=await vscode.commands.executeCommand('vscode.executeFormatDocumentProvider',uri,{tabSize:4,insertSpaces:true});
  // The editor can split a full-document replacement into minimal edits.
  let formatted=doc.getText();
  for (const edit of edits.slice().sort((a,b)=>b.range.start.compareTo(a.range.start))){
    formatted=formatted.slice(0,doc.offsetAt(edit.range.start))+edit.newText+
        formatted.slice(doc.offsetAt(edit.range.end));
  }
  assert.equal(formatted,'نوم = "حسن"\nوليکه(نام)\n');
  const commands = await vscode.commands.getCommands();
  for (const name of ['test','run','check','project','debug','repl']) assert.ok(commands.includes('jaba.'+name));
  assert.equal(fs.readFileSync(uri.fsPath,'utf8'),doc.getText());
  console.log('Jaba VSIX activation, J1001, completion, formatting and six commands passed');
};
