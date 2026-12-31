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
