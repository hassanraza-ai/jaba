# Jaba · ژبه

Install the Jaba development compiler on your PATH and check `jaba --version` in a terminal. Open a trusted project folder with `jaba.toml` at its root. Open a UTF-8 `.jaba` file. Type `walika` and request completion to insert `وليکه`.

The extension starts `jaba khidmatgar` over standard I/O for diagnostics, definitions, completion and formatting. The command palette offers **Jaba** actions for checking, running and debugging a file, running or testing a project and opening a terminal session. File commands save the active document first. Project commands use the saved files in the open folder. Running, testing or debugging executes local code.

## Build locally

Use Node.js 22 or newer, npm and the VS Code extension packaging tool. In this directory run `npm ci --ignore-scripts`, then `npx --yes @vscode/vsce@3.6.2 package --allow-missing-repository --skip-license`. Install the resulting file with **Extensions → Install from VSIX**. The installed extension needs neither npm nor a hosted service. Jaba itself runs without this extension.

## First session

Install the VSIX in VS Code or VSCodium from a local file. Use a trusted compiler from PATH or set the absolute path in the user setting `jaba.compilerPath`. Run **Jaba: Restart language server**, then **Jaba: Show compiler and project**. Check the executable, version and selected manifest directory. A loose file uses its containing folder for execution.

Save a new UTF-8 file as `salam.jaba`. Type `walika`, invoke completion and accept `وليکه`. Add `("Jaba")` and run **Jaba: Run file**. Try `jb_ka` for an indented template. Use **Insert Roman Pashto word** for deliberate insertion in strings or comments. Search by Roman spelling, Pashto spelling or meaning. Each entry shows a line of code, which can be part of a larger block. With multiple cursors, one choice replaces all selections in a single undo step. Escape dismisses the picker. A document or selection change while it is open cancels insertion. **Inspect logical text order** shows the selected characters or the current line in storage order. If joining looks wrong, try a font with Pashto support.

Open a project containing `jaba.toml` for project commands. Review the save prompt. Stop a running task with **Jaba: Stop Jaba tasks**. A missing compiler leaves static highlighting and snippets available. Use `jaba wagora salam.jaba` to compare diagnostics. Disable or uninstall the extension in Extensions and remove the optional user setting to return to terminal-only use.

## Graphical debugging on main

Build the CLI and runtime together from the current checkout. The older v0.6.0 release supports the terminal debugger only. In Run and Debug, create a Jaba launch configuration for the saved file. Use the following fields for a module project opened at its root.

```json
{
  "type": "jaba",
  "request": "launch",
  "name": "Jaba project",
  "program": "${workspaceFolder}/src/main.jaba",
  "projectRoot": "${workspaceFolder}",
  "stopOnEntry": true
}
```

Omit projectRoot for a standalone file. Set breakpoints on executable statements before continuing. Use Step Into, Step Over, Step Out, Continue, Call Stack and Locals. Debugging operates on the main task. Breakpoint changes reach the process at the next resume. Caller values are snapshots at statement boundaries. At most 128 local entries and 512 characters per value are shown. The protocol uses stdin, so use Run for programs requiring interactive input. Conditional breakpoints, evaluation, pausing a running process and mutation from the inspector are unsupported. The terminal fallback is `jaba palatana`.
