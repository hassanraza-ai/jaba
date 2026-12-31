// Read the exact practice ZIP layout. Validate all paths and sizes before
// decompression. Never unpack an incoming directory tree onto a host.
const enc = new TextEncoder();
const decode = (bytes) =>
  new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(bytes);
const max = 65536;
export const manifest =
  '[package]\nname = "practice"\nversion = "0.1.0"\ncompiler = "0.6.0"\nentry = "src/main.jaba"\n';

export function valid(name) {
  const parts = name.split("/");
  if (parts.length > 8 || name !== name.normalize() || enc.encode(name).length > 120)
    return false;
  const last = parts.pop();
  const simple = /^[\p{L}\p{N}_-][\p{L}\p{N}\p{M}_-]*$/u;
  const [stem, ext, ...rest] = last.split(".");
  const reserved = /^(con|prn|aux|nul|com[1-9¹²³]|lpt[1-9¹²³])$/i;
  return (
    !rest.length &&
    ["jaba", "txt", "json", "csv", "toml", "md"].includes(ext) &&
    !["stdin.txt", "jaba.toml"].includes(name.toLowerCase()) &&
    (ext === "jaba" || parts[0]?.toLowerCase() !== "src") &&
    [...parts, stem].every((part) => simple.test(part) && !reserved.test(part))
  );
}
function check(ok) {
  if (!ok) throw Error("Invalid project ZIP, duplicate name or size limit.");
}
export function validate(files, stdin) {
  check(files && Object.hasOwn(files, "main.jaba") && typeof stdin === "string");
  check(Object.keys(files).length <= 32 && enc.encode(stdin).length <= max);
  const seen = new Set();
  let size = 0;
  for (const [name, text] of Object.entries(files)) {
    const key = name.normalize().toLowerCase();
    check(valid(name) && !seen.has(key) && typeof text === "string");
    seen.add(key);
    size += enc.encode(text).length;
  }
  check(size <= max);
}
function crc32(bytes) {
  let n = -1;
  for (const byte of bytes) {
    n ^= byte;
    for (let i = 0; i < 8; i++) n = (n >>> 1) ^ (n & 1 ? 0xedb88320 : 0);
  }
  return (n ^ -1) >>> 0;
}
async function expand(input, size, method) {
  if (!method) {
    check(input.length === size);
    return input;
  }
  const reader = new Blob([input]).stream()
    .pipeThrough(new DecompressionStream("deflate-raw")).getReader();
  const out = new Uint8Array(size);
  let at = 0;
  try {
    for (;;) {
      const { value, done } = await reader.read();
      if (done) break;
      check(at + value.length <= size);
      out.set(value, at);
      at += value.length;
    }
    check(at === size);
    return out;
  } finally {
    await reader.cancel().catch(() => {});
  }
}
export async function readBundle(bytes) {
  const end = bytes.length - 22;
  check(end >= 0 && bytes.length <= 196608);
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const u16 = (i) => view.getUint16(i, true);
  const u32 = (i) => view.getUint32(i, true);
  const count = u16(end + 10);
  const directory = u32(end + 16);
  check(u32(end) === 0x06054b50 && u32(end + 4) === 0 && u16(end + 20) === 0);
  check(count >= 3 && count <= 34 && u16(end + 8) === count);
  check(directory + u32(end + 12) === end);
  const records = [];
  const names = new Set();
  let pos = directory, offset = 0, total = 0;
  for (let i = 0; i < count; i++) {
    check(pos + 46 <= end && u32(pos) === 0x02014b50);
    const flags = u16(pos + 8), method = u16(pos + 10), crc = u32(pos + 16);
    const compressed = u32(pos + 20), size = u32(pos + 24), len = u16(pos + 28);
    check((flags & ~0x806) === 0 && [0, 8].includes(method));
    check(!u16(pos + 30) && !u16(pos + 32) && !u16(pos + 34));
    check([0, 8].includes(u32(pos + 38) >>> 28));
    check(pos + 46 + len <= end && u32(pos + 42) === offset);
    const path = decode(bytes.subarray(pos + 46, pos + 46 + len));
    const key = path.normalize().toLowerCase();
    check(!names.has(key) && size <= max);
    names.add(key);
    let name = null;
    if (path !== "practice/jaba.toml" && path !== "practice/stdin.txt") {
      const prefix = path.endsWith(".jaba") ? "practice/src/" : "practice/";
      check(path.startsWith(prefix));
      name = path.slice(prefix.length);
      check(valid(name));
      total += size;
      check(total <= max);
    } else if (path === "practice/jaba.toml") {
      check(size === enc.encode(manifest).length);
    }
    const start = offset + 30 + len;
    check(start + compressed <= directory && u32(offset) === 0x04034b50);
    check(u16(offset + 6) === flags && u16(offset + 8) === method);
    check(u32(offset + 14) === crc && u32(offset + 18) === compressed);
    check(u32(offset + 22) === size && u16(offset + 26) === len && !u16(offset + 28));
    check(decode(bytes.subarray(offset + 30, start)) === path);
    records.push({ path, name, size, method, crc, start, compressed });
    offset = start + compressed;
    pos += 46 + len;
  }
  check(pos === end && offset === directory);
  for (const key of ["practice/jaba.toml", "practice/stdin.txt", "practice/src/main.jaba"])
    check(records.some((record) => record.path === key));
  const files = Object.create(null);
  let stdin;
  for (const { path, name, size, method, crc, start, compressed } of records) {
    const data = await expand(bytes.subarray(start, start + compressed), size, method);
    check(crc32(data) === crc);
    const text = decode(data);
    if (name) files[name] = text;
    else if (path === "practice/stdin.txt") stdin = text;
    else check(text === manifest);
  }
  validate(files, stdin);
  return { files, stdin };
}
