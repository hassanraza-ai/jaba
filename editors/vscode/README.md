# Jaba · ژبه

Install the Jaba development compiler on your PATH and check `jaba --version` in a terminal. Open a trusted project folder with `jaba.toml` at its root. Open a UTF-8 `.jaba` file. Type `walika` and request completion to insert `وليکه`.

The extension starts `jaba khidmatgar` over standard I/O for diagnostics, definitions, completion and formatting. The command palette offers **Jaba** actions for checking, running and debugging a file, running or testing a project and opening a terminal session. File commands save the active document first. Project commands use the saved files in the open folder. Running, testing or debugging executes local code.

## Find the compiler after installation

The private 0.6.5 adapter uses an explicit absolute `jaba.compilerPath` from machine settings first. An invalid explicit choice stops discovery. Without a selection it tries absolute entries in the editor's PATH. If a desktop launch omitted the terminal PATH, it also checks the Ubuntu system command, registered kit layouts under `/opt` on macOS and the standard Windows Program Files and per-user Programs folders. A nonstandard Windows setup location needs PATH or an explicit selection.

If more than one fallback kit matches, choose the intended release in user settings and run **Jaba: Restart language server**. Use **Jaba: Show compiler and project** to confirm the selection. A local inventory identifies a layout. Install only a kit you trust. The OS build tools still need to be available when you build from the editor.

## Build locally

Use Node.js 22 or newer, npm and the VS Code extension packaging tool. In this directory run `npm ci --ignore-scripts`, then `npx --yes @vscode/vsce@3.6.2 package --allow-missing-repository`. Install the resulting file with **Extensions → Install from VSIX**. The installed extension needs neither npm nor a hosted service. Jaba itself runs without this extension.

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

## Private development package

The 0.6.5 VSIX declares VS Code ^1.90.0. Use a matching development compiler from the same Git revision, with the runtime for your operating system. Both the new compiler and the released compiler can report 0.6.0. The version string alone cannot identify the development features. Restricted or virtual workspaces do not activate the extension. Installation from a file needs no marketplace account.

On Ubuntu 24.04 with Python 3.11+, run these commands from the repository root after checking out the intended revision.

```sh
(cd editors/vscode && npm ci --ignore-scripts)
mkdir -p dist
(cd editors/vscode && npx --yes @vscode/vsce@3.6.2 package -o ../../dist/jaba.vsix)
python3 scripts/editor_bundle.py dist/jaba.vsix dist/editor-kit
(cd dist/editor-kit && sha256sum --quiet -c SHA256SUMS)
```

Use the versioned VSIX inside the new directory. The full source revision is in `bundle.json`. The `editors` directory includes source adapters, setup instructions and removal steps. Some adapters require a separate build or their own dependencies. The `notices` directory supplies upstream license texts for the installed npm dependencies. Jaba’s own extension code uses Apache 2.0. This local package is unsigned and has not been submitted to a marketplace.

To remove, uninstall **Jaba · ژبه** from Extensions, restart the host and remove only the compiler path setting you added. Restore a saved VSIX and the matching compiler to roll back. Keep your projects and personal settings. For [support](https://github.com/hassanraza-ai/jaba/issues), include the OS, host version, kit revision and a minimal fictional example. Remove personal paths and data from logs before sharing.

### Restart a debug session

In a trusted workspace, save your files and start the debugger. Use Restart to launch again with the same compiler, entry point, working directory and breakpoints. Jaba clears old locals and waits for the previous process to close before launching its replacement. Stop during a restart cancels the replacement. Save changes before restarting. A compiler error ends the session and appears in the Debug Console.
