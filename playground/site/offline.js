// Offline use is opt-in. The only persisted content here is the static bundle.
// Project storage, including other tabs' recovered copies, is independent.
const $ = id => document.getElementById(id);
$("revision").textContent = document.documentElement.dataset.practice.slice(0, 12);
const scope = new URL("./", location.href).href;
const prefix = "jaba-practice:" + scope + ":";
const labels = {
  unavailable: ["دا براؤزر افلاين نقل نه شي ساتلے.", "Offline storage needs a supported browser on HTTPS or localhost."],
  empty: ["افلاين نقل نشته.", "No offline copy."],
  ready: ["افلاين نقل تيار دے.", "Offline copy ready."],
  staging: ["فايلونه کتل کېږي…", "Checking files…"],
  pending: ["نوے نقل تيار دے. خپل کار خوندي کړه.", "Update ready. Save your work before switching."],
  old: ["نقل زوړ دے. بيا يې تازه کړه.", "Different offline version. Check for updates."],
  failed: ["نقل بدل نه شو. بيا کوشش وکړه.", "Update interrupted. Try again."],
  busy: ["اول نور ټېبونه بند کړه.", "Close other practice tabs before applying."],
  save: ["اول پروژه خوندي کړه يا ZIP ښکته کړه.", "Save the project or export a backup before reloading."],
  error: ["د براؤزر ځاے وګوره.", "Could not check storage."],
};
function report(key, revision = "") {
  $("offlineState").textContent = labels[key][document.documentElement.lang === "ps" ? 0 : 1]
    + (revision ? " · " + revision.slice(0, 12) : "");
  $("offlineState").dataset.state = key;
  $("applyCache").hidden = key !== "pending" && key !== "busy";
}
function send(worker, action) {
  return new Promise((resolve, reject) => {
    const channel = new MessageChannel();
    const timeout = setTimeout(() => { channel.port1.close(); reject(Error("Timeout")); }, 6000);
    channel.port1.onmessage = event => {
      clearTimeout(timeout);
      channel.port1.close();
      resolve(event.data);
    };
    worker.postMessage(action, [channel.port2]);
  });
}
async function registration() {
  const reg = await navigator.serviceWorker.getRegistration(scope);
  if (reg?.scope !== scope) return null;
  const worker = reg.installing || reg.waiting || reg.active;
  if (worker && worker.scriptURL !== new URL("sw.js", scope).href)
    throw Error("Another worker manages this scope");
  return reg;
}
async function settled(worker, final) {
  if (!worker) return;
  await new Promise((resolve, reject) => {
    function check() {
      if (!final.includes(worker.state) && worker.state !== "redundant") return;
      worker.removeEventListener("statechange", check);
      if (worker.state === "redundant") reject(Error("Interrupted"));
      else resolve();
    }
    worker.addEventListener("statechange", check);
    check();
  });
}
async function inspect(reg) {
  // A first installation also enters "installed" briefly. Without a prior
  // active worker it will activate on its own, so never offer Apply there.
  const incoming = reg?.installing || reg?.waiting;
  if (incoming) {
    await settled(incoming, reg.active ? ["installed", "activating", "activated"] : ["activated"]);
  }
  if (reg?.waiting) return report("pending", await send(reg.waiting, "version"));
  if (!reg?.active) return report("empty");
  await settled(reg.active, ["activated"]);
  const info = await send(reg.active, "inspect");
  if (info === "failed") return report("error");
  const revision = info.version || info; // Pre-P5 workers reply with a version string.
  $("rollbackCache").hidden = !info.previous;
  if (info.valid === false) return report("failed");
  report(revision === document.documentElement.dataset.practice ? "ready" : "old", revision);
}
async function action(kind) {
  const controls = [$("rollbackCache"), $("updateCache"), $("clearCache"), $("applyCache")];
  controls.forEach(b => b.disabled = true);
  $("rollbackCache").hidden = true;
  report("staging");
  try {
    if (!("serviceWorker" in navigator) || !window.caches) return report("unavailable");
    let reg = await registration();
    if (kind === "clear") {
      if (reg?.installing) await settled(reg.installing, ["installed", "activating", "activated"]);
      if (reg && !(await reg.unregister())) throw Error("Still registered");
      for (const key of await caches.keys()) if (key.startsWith(prefix)) await caches.delete(key);
      return report("empty");
    }
    if (kind === "update") {
      if (reg) await reg.update();
      else reg = await navigator.serviceWorker.register("sw.js", { scope, updateViaCache: "none" });
    }
    if (kind === "rollback" && reg?.active) {
      if (["Unsaved", "Saving…"].includes($("saved").dataset.original)) return report("save");
      const result = await send(reg.active, "rollback");
      if (result === "busy") {
        report("busy");
        $("applyCache").hidden = true;
        $("rollbackCache").hidden = false;
        return;
      }
      if (!/^[a-f0-9]{64}$/.test(result)) return report("failed");
      location.reload();
      return;
    }
    if (kind === "apply" && reg?.waiting) {
      if (["Unsaved", "Saving…"].includes($("saved").dataset.original)) return report("save");
      const next = reg.waiting;
      if (await send(next, "apply") === "busy") return report("busy");
      await settled(next, ["activated"]);
      location.reload();
      return;
    }
    await inspect(reg);
  } catch {
    report(kind === "update" ? "failed" : "error");
  } finally {
    controls.forEach(b => b.disabled = false);
  }
}
$("offline").onclick = () => {
  $("offlineDialog").showModal();
  action("inspect");
};
$("updateCache").onclick = () => action("update");
$("rollbackCache").onclick = () => action("rollback");
$("clearCache").onclick = () => action("clear");
$("applyCache").onclick = () => action("apply");
$("backupCache").onclick = () => $("zip").click();
