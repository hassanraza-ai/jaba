const version = "433b11cc3e6d50f8420a97bd8ecad44c87f5c906e80d296fee21e1d8d99b7731", files = {"index.html": "640e0291fb95e079a05daee2a00fac48de8d70989fa7a82731ede32f2ee5b685", "bundle.js": "78b81fe6bf7ee218f573e0089879be59f22ff9bdb0aa13c1354d3a6ce11b9d0c", "style.css": "14dbf6200c24ae2252bb48302fddbeb9b3884482a7a910abf7114c4316f4758e", "worker.js": "3ffe2ea93a80e0cd0e92de235542440e7a4cdb698327d1262e897a905893ff8c", "jaba.wasm": "3f80009bb4d3e40a4d0a6f7edc1b910b6c9ec9c2d26ebe01f89878d014842fd6", "examples.json": "3f7ce9fcaebb7b525d4b6989baca174d9839a5124bea5f097a925d8b3e765a34", "words.txt": "ed1458e87443f134909ef64420a3b61f3d36aa97a685b5b57f62c5dc658d1eb1", "notices.txt": "b8b618cf627e428c833c102659b672031abd4c2d63f0523dd8aa917cdbb68333", "catalog.html": "0b79668825b481fab4e9f2b804b712ae5d26f4f372b726d4c93545add6e9614b", "catalog.json": "5cb3dbc57abbba96c1ae4dea32ade1a80ba5a7d113efd7c0da5c6acee1f127ea", "course/index.html": "3a79e48308ab33c5f1b5548fe708de2e7743b73b2ff08dbd6b977b2f32df6528", "course/course.css": "0517d3627ff6ea360cdb108e55815882232d0dccaa76c6d6d8415d3ad3b7fbab", "course/condition-solution.zip": "0c09a4445885d64810def678a9f1ed00cbe567ee36006f317088bea9d379ec47", "course/condition-start.zip": "d700f2a64ad4a8cb377e69368d5b759c8cfa43f7898ddd815cb160f5041133f3", "course/error-solution.zip": "830227c5b5c3b2e5998cf8035e50317793f51b6f3701b2e6aee36d01cd5af8c8", "course/error-start.zip": "cc3d076e744d6bd829d7853d0dbb5724fb3f2a988117fb30d58fb4d941ff85e7", "course/function-solution.zip": "d68cf10e35f1c98aec29cc20a809a4dbf33bed1d1e42a5d60e12c8e0e8be8003", "course/function-start.zip": "527e353afca598aeb6e5b33e915334e192b2fbb0ce1878a36ebaed98e567bcbc", "course/http-solution.zip": "0e588f3b0d492ee35879960b9cd8c85995bf2d8ad3ad8058b5bb593cf8636572", "course/http-start.zip": "2d6e36c6bd128196f93616287d3ee7f3a1192be3db38a312450cbb8d0389169d", "course/largest-solution.zip": "3faba1892b59c84f22dc70adc97f0af121fd5ce072556ad6f8f1db834d840463", "course/largest-start.zip": "dbe82c4701c019a8795ba0981939f4ea470994e57ea7f847e8a06137cc5d1f27", "course/list-solution.zip": "b769165d1ce9ee058ce96fe90a559052d97773d68efe9730d97f82bb08335b29", "course/list-start.zip": "9fdd540aabe3414bccc453160769097bb0cd339e2b09eddcd892cbeca4ceee85", "course/loop-solution.zip": "72f94bf35d6f269c86aad36bd6441219bcc139cd3e56c1dba9843aaf76545c83", "course/loop-start.zip": "7abeba116f7cbaf8e86d1276a52f83464fbd603e29bb5d37db2e11f36671fc4a", "course/module-solution.zip": "753aebf8789eb56c6b953b9c5a88c974543c59d60b40e94e8b1cb905c93fe1a3", "course/module-start.zip": "4a3ffdcb2952057b5e5aaf93a11cee3d734f6df1bce446f753ebaba1fb5393ce", "course/numbers-solution.zip": "bbe5b99710bf088845d77b24da8fa61e8f920d797ad155cb67bb602819450c66", "course/numbers-start.zip": "0cfe263c1d2ea94129060e2579394df31ea20f3740259a78e2f27b28f5193038", "course/ownership-solution.zip": "61174e80206d9823648c41a99aec87b400053453d682353434cb617afb93b417", "course/ownership-start.zip": "3a1f8e0a81a2c688bd5e0da5901ce00172997ce667094b63b15ab8bb059fc894", "course/register-solution.zip": "bafd940492d678fda1659f542452108858bda170780e5b2e2c58b96c19a876db", "course/register-start.zip": "edce7f0bb6744f0ecda5983105bbd444e3aa20c493ee34737cd1f5bd81f2fe77", "course/salam-solution.zip": "9b5b7c12673f156ebf9aa8a0d7e36142d16995bb125ad9932a79b3d8cd95f4c4", "course/salam-start.zip": "06bcc7b6ff3a05708d45e1efa06292db4ab4ebf246acc194ed9686d3515a0c32", "course/sqlite-solution.zip": "6b2d3533c8a7aab6ba5d23170bb742596795278009d5d2924543f5c22f1169e2", "course/sqlite-start.zip": "aa5ad81f1e0736a3cd9cc41b01f1b9c94e56f3ed3288e45c5a1507def9df5534"};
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
