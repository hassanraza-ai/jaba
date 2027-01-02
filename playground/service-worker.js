// The generated header pins the static assets. No project data enters these caches.
const scope = self.registration.scope;
const prefix = "jaba-practice:" + scope + ":";
const url = path => new URL(path, scope).href;
const stateKey = url(".versions");
const stateCache = prefix + "versions";
const home = new Map([["", "index.html"], ["course/", "course/index.html"],
  ["guide/", "guide/index.html"]].map(([path, index]) => [url(path), url(index)]));

async function state() {
  const item = await caches.match(stateKey, {cacheName: stateCache});
  return item ? item.json() : null;
}
async function select(current, previous) {
  // A single metadata write switches the complete set, including on worker restart.
  const cache = await caches.open(stateCache);
  await cache.put(stateKey, Response.json({current, previous}));
}
async function matches(response, expected) {
  if (response?.status !== 200) return false;
  const hash = new Uint8Array(await crypto.subtle.digest("SHA-256", await response.arrayBuffer()));
  return [...hash].map(b => b.toString(16).padStart(2, "0")).join("") === expected;
}
async function verified(release) {
  if (!release || !await caches.has(prefix + release.version)) return false;
  const cache = await caches.open(prefix + release.version);
  for (const [path, digest] of Object.entries(release.files)) {
    if (!await matches(await cache.match(url(path), {ignoreVary: true}), digest)) return false;
  }
  return true;
}
async function download() {
  const release = {version, files};
  if (await verified(release)) return;
  const name = prefix + version;
  const cache = await caches.open(name);
  try {
    for (const [path, expected] of Object.entries(files)) {
      const response = await fetch(url(path), {
        cache: "no-store", credentials: "omit", redirect: "error",
      });
      if (!await matches(response.clone(), expected)) throw Error("Mixed practice versions at " + path);
      await cache.put(url(path), response);
    }
  } catch (error) {
    await caches.delete(name);
    throw error;
  }
}
self.addEventListener("install", event => event.waitUntil(download()));
self.addEventListener("activate", event => event.waitUntil((async () => {
  const old = await state();
  const current = {version, files};
  let previous = null;
  for (const prior of [old?.current, old?.previous]) {
    if (prior?.version !== version && await verified(prior)) {
      previous = prior;
      break;
    }
  }
  await select(current, previous);
  await self.clients.claim();
  const keep = [stateCache, prefix + version, prefix + previous?.version];
  for (const key of await caches.keys()) {
    if (key.startsWith(prefix) && !keep.includes(key)) await caches.delete(key);
  }
})()));
self.addEventListener("fetch", event => {
  if (event.request.method !== "GET" || !event.request.url.startsWith(scope)) return;
  const target = new URL(event.request.url);
  target.hash = "";
  const key = home.get(target.href) || target.href;
  event.respondWith((async () => {
    const release = (await state())?.current;
    if (!release) return fetch(event.request); // The user cleared offline storage.
    const path = key.slice(scope.length);
    if (!Object.hasOwn(release.files, path)) return fetch(event.request);
    const saved = await caches.match(key, {cacheName: prefix + release.version, ignoreVary: true});
    // Browser eviction must not silently mix workers or data from another build.
    if (saved) return saved;
    const fresh = await fetch(key, {cache: "no-store", credentials: "omit", redirect: "error"});
    if (!await matches(fresh.clone(), release.files[path])) return Response.error();
    await (await caches.open(prefix + release.version)).put(key, fresh.clone());
    return fresh;
  })());
});
self.addEventListener("message", event => {
  const port = event.ports[0];
  if (!port || !event.source?.url.startsWith(scope)) return;
  event.waitUntil((async () => {
    const action = event.data;
    if (action === "apply" || action === "rollback") {
      const pages = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
      if (pages.some(page => page.id !== event.source.id && page.url.startsWith(scope))) {
        port.postMessage("busy");
        return;
      }
      if (action === "rollback") {
        const saved = await state();
        if (!await verified(saved?.previous)) return port.postMessage("failed");
        await select(saved.previous, saved.current);
        return port.postMessage(saved.previous.version);
      }
      await self.skipWaiting();
    }
    if (action === "inspect") {
      const saved = await state();
      return port.postMessage({version: saved?.current.version, previous: saved?.previous?.version,
        valid: await verified(saved?.current)});
    }
    port.postMessage(version);
  })().catch(() => port.postMessage("failed")));
});
