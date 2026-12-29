# Jaba · ژبه

Install the Jaba development compiler on your PATH and check `jaba --version` in a terminal. Open a trusted project folder with `jaba.toml` at its root. Open a UTF-8 `.jaba` file. Type `walika` and request completion to insert `وليکه`.

The extension starts `jaba khidmatgar` over standard I/O for diagnostics, definitions, completion and formatting. The command palette offers **Jaba** actions for checking, running and debugging a file, running or testing a project and opening a terminal session. File commands save the active document first. Project commands use the saved files in the open folder. Running, testing or debugging executes local code.

## Build locally

Use Node.js 22 or newer, npm and the VS Code extension packaging tool. In this directory run `npm ci --ignore-scripts`, then `npx --yes @vscode/vsce@3.6.2 package --allow-missing-repository --skip-license`. Install the resulting file with **Extensions → Install from VSIX**. The installed extension needs neither npm nor a hosted service. Jaba itself runs without this extension.
