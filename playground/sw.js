const version = "25cf9dd5ad05c3a42e26d0a786fc7f7c448e15b0a213d3a1c747bd5ea4506543", files = {"index.html": "be43863412613a28125f591d1658bc6cdd6384906ddc959331f97ef0390086c4", "bundle.js": "78b81fe6bf7ee218f573e0089879be59f22ff9bdb0aa13c1354d3a6ce11b9d0c", "style.css": "14dbf6200c24ae2252bb48302fddbeb9b3884482a7a910abf7114c4316f4758e", "worker.js": "3ffe2ea93a80e0cd0e92de235542440e7a4cdb698327d1262e897a905893ff8c", "jaba.wasm": "3f80009bb4d3e40a4d0a6f7edc1b910b6c9ec9c2d26ebe01f89878d014842fd6", "examples.json": "3f7ce9fcaebb7b525d4b6989baca174d9839a5124bea5f097a925d8b3e765a34", "words.txt": "ed1458e87443f134909ef64420a3b61f3d36aa97a685b5b57f62c5dc658d1eb1", "notices.txt": "76b9b834b0d6b2940c1601c869ddf957ac5682790d5434196ee19374057fa1a9", "catalog.html": "0b79668825b481fab4e9f2b804b712ae5d26f4f372b726d4c93545add6e9614b", "catalog.json": "5cb3dbc57abbba96c1ae4dea32ade1a80ba5a7d113efd7c0da5c6acee1f127ea", "course/index.html": "3a79e48308ab33c5f1b5548fe708de2e7743b73b2ff08dbd6b977b2f32df6528", "course/course.css": "0517d3627ff6ea360cdb108e55815882232d0dccaa76c6d6d8415d3ad3b7fbab", "course/condition-solution.zip": "7b54553f6f4dd8c0fb35204666da56ab8ab05b6088cb5e848b04401823e83e36", "course/condition-start.zip": "c56f0aa2cd20c2e61dd5d5bbdc013c1474362fcbd8c8a17ba6c22e6f383776de", "course/error-solution.zip": "33516f0e1b263200e62981175e1d8cb6f375aa36e54135ce6e9af5873772d992", "course/error-start.zip": "73a64e99a70a69fef5ba0101cce1370d1e97c7f0d8aec0c83e0483f0de458e72", "course/function-solution.zip": "8363a0218d299618dfa0a56692396c0d59050dd038b27d4917f419ffa8ee23a4", "course/function-start.zip": "f552be4183c376694e8857dfb4ccfa6e8c92035ae9edde41d78251d4e71b3f9f", "course/http-solution.zip": "f1a87017fdaf94ce547a6dca431245b46b8ba14028b6e2bd516f69957e92a4a7", "course/http-start.zip": "df74eacad388314a74dc5d2ddfebeb12d93293f5c80edc1d590e99250db7192f", "course/largest-solution.zip": "e45d8d6ca48dec6434e557259eff66c6c5d8c44f9c513045c081de14cb0bb0b3", "course/largest-start.zip": "b78afbbadf562626fbe0be670537078e79c4d440fdd94db665c4efaecc5cf0cc", "course/list-solution.zip": "6008cbf016f00006a2f0dc2fadf65c2e380a1a2bcd71a4379811590cd9bb9490", "course/list-start.zip": "7d88e71651f251dc661dece9e81038babe422931f0f4bd75f82350fe5b0981df", "course/loop-solution.zip": "4da5bf5c9b38c5103b6056ccac94e4371e031bd5d922344bf16c3067ac839bc6", "course/loop-start.zip": "f060c00cfeb01213d496a76f3884607c3323156aa47c9087b8c0ef3ca65350d1", "course/module-solution.zip": "93070daddbf6b1093f4fa0bf55456a5e6eb58a95b67d735bce7e3a68ab44536a", "course/module-start.zip": "16fb19fe4db2a8e1307fb67e95e8364826db22084226e3525b5956425be60f76", "course/numbers-solution.zip": "07d61c535caddabccdaeef7c24f19b1e0be89d21ea182adc9506ab557f0c92b2", "course/numbers-start.zip": "cb29a1cde078f3b4a83bbd61e2d65105c3b602e7ea054ac392c40ee75c2eedf4", "course/ownership-solution.zip": "b1842e0921881785b8b8a8b6bc3ac5f452de2bec4ea3506653723a2e46d32ff8", "course/ownership-start.zip": "be2210d2297dbead7a3b35e047692a941da17431215f492965bf9502e666ac3a", "course/register-solution.zip": "f73b0411e0e574a9ec350ee305c697cbbc5bfd13c2a11a4e367103aa3d736e4f", "course/register-start.zip": "e8fd33a176dceb416449de27f28fa388f5bdfcdd09b8d3e19e4a73be5aae0b02", "course/salam-solution.zip": "3780fb563957ad5b87216bf41f1c59dc2f910875b682a3827f2d2d9db548550d", "course/salam-start.zip": "8552d621f36bc271d10cca09b627b80b9205205bce5b08a80eaf75a38a349622", "course/sqlite-solution.zip": "fd57c77cbfb6729740840dd0360f6487c76a2fb7841ef269134a7d1f4b507335", "course/sqlite-start.zip": "d2fa2559f84fb07df22b452237c195edb90fdd6f2519f63cfa2b4a988659f5c0"};
// scripts/practice_offline.py supplies version and files from the build.
// A cache belongs to one practice scope. Other Jaba sites can share the origin.
const scope = self.registration.scope;
const prefix = "jaba-practice:" + scope + ":";
const cacheName = prefix + version;
const url = (path) => new URL(path, scope).href;
const assets = new Set(Object.keys(files).map(url));
const home = new Map([["", "index.html"], ["course/", "course/index.html"]]
  .map(([path, index]) => [url(path), url(index)]));

async function download() {
  const cache = await caches.open(cacheName);
  try {
    for (const [path, expected] of Object.entries(files)) {
      const response = await fetch(url(path), {
        cache: "no-store", credentials: "omit", redirect: "error",
      });
      if (response.status !== 200) throw Error("Missing " + path);
      const bytes = await response.clone().arrayBuffer();
      const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", bytes));
      const actual = [...hash].map(b => b.toString(16).padStart(2, "0")).join("");
      if (actual !== expected) throw Error("Mixed practice versions at " + path);
      await cache.put(url(path), response);
    }
  } catch (error) {
    await caches.delete(cacheName);
    throw error;
  }
}
self.addEventListener("install", event => event.waitUntil(download()));
self.addEventListener("activate", event => event.waitUntil((async () => {
  await self.clients.claim();
  for (const key of await caches.keys()) {
    if (key.startsWith(prefix) && key !== cacheName) await caches.delete(key);
  }
})()));
self.addEventListener("fetch", event => {
  if (event.request.method !== "GET") return;
  // Navigation requests can include a #lesson or #p-UUID. The fragment is
  // local UI state, never part of the static asset or a reason to go online.
  const target = new URL(event.request.url);
  target.hash = "";
  const key = home.get(target.href) || target.href;
  if (!assets.has(key)) return;
  event.respondWith((async () => {
    const saved = await caches.match(key, { cacheName, ignoreVary: true });
    return saved || fetch(event.request);
  })());
});
self.addEventListener("message", event => {
  const port = event.ports[0];
  if (!port || !event.source?.url.startsWith(scope)) return;
  event.waitUntil((async () => {
    if (event.data === "apply") {
      const pages = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
      if (pages.some(page => page.id !== event.source.id && page.url.startsWith(scope))) {
        port.postMessage("busy");
        return;
      }
      await self.skipWaiting();
    }
    port.postMessage(version);
  })());
});
