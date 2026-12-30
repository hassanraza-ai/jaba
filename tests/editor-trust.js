// Exercise activation with a restricted workspace. Fail on any attempt to
// inspect a compiler setting, register executable actions or start a server.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const manifest = require("../editors/vscode/package.json");
assert.equal(manifest.capabilities.untrustedWorkspaces.supported, false);
assert.equal(
  manifest.contributes.configuration.properties["jaba.compilerPath"].scope,
  "machine",
);
const deny = () => assert.fail("Unexpected restricted-mode operation");
const workspace = new Proxy(
  { isTrusted: false },
  {
    get(target, key) {
      if (key !== "isTrusted") deny();
      return target[key];
    },
  },
);
const context = {
  module: { exports: {} },
  require(id) {
    switch (id) {
      case "vscode":
        return { workspace, window: {} };
      case "vscode-languageclient/node":
        return {
          LanguageClient: class {
            constructor() {
              deny();
            }
          },
        };
      case "./paths":
        return { compiler: deny, project: deny };
      case "node:child_process":
        return { execFile: deny };
      case "node:path":
        return require(id);
      default:
        deny();
    }
  },
};
vm.runInNewContext(
  fs.readFileSync("editors/vscode/extension.js", "utf8"),
  context,
);
context.module.exports
  .activate({})
  .then(() => {
    console.log(
      "Restricted activation stayed inert and compiler path is machine-only",
    );
  })
  .catch((e) => {
    console.error(e);
    process.exitCode = 1;
  });
