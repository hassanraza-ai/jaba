// A lexical fallback while source is incomplete. Use the same built-in
// signatures that the catalog generator reads for the practice reference.
import catalog from "../dist/playground/catalog.json";

export function candidates(doc, pos, word, from) {
  const previous = doc.sliceString(0, from);
  const member = previous.match(/([\p{L}\p{N}_]+)\.$/u);
  if (member) {
    return catalog.entries
      .filter((e) => e.module === member[1] && (e.name.startsWith(word) || e.roman.startsWith(word)))
      .map((e) => ({
        label: e.name,
        detail: "(" + e.arguments.join(", ") + ") → " + e.result + " · " + e.roman,
        info: e.note,
        apply: e.name,
        type: "function",
      }));
  }
  const scope = new Map(), lines = previous.split("\n");
  const indent = (s) => s.match(/^\s*/)[0].length;
  let ceiling = indent(lines.pop());
  const remember = (label, detail) => {
    if (label.toLowerCase().startsWith(word) && !scope.has(label))
      scope.set(label, { label, detail, type: "variable" });
  };
  for (const raw of lines.reverse()) {
    const s = raw.trim(), level = indent(raw);
    if (!s || s.startsWith("#") || level > ceiling) continue;
    const fn = s.match(/^(?:ښکاره\s+)?کار_وکړه\s+([\p{L}\p{N}_]+)\(([^)]*)\)/u);
    if (fn) {
      remember(fn[1], "(" + fn[2] + ")");
      if (ceiling > level) {
        for (const param of fn[2].split(/[،,]/u)) {
          const label = param.trim().match(/^[\p{L}_][\p{L}\p{M}\p{N}_]*/u);
          if (label) remember(label[0], "parameter");
        }
      }
      // A separate function cannot see locals of earlier functions.
      if (level < ceiling) break;
    }
    const binding = s.match(/^(?:بدلېدونکی\s+)?([\p{L}_][\p{L}\p{M}\p{N}_]*)\s*(?::[^=]*)?=(?!=)/u);
    if (binding) remember(binding[1], "local");
    ceiling = level;
  }
  return [...scope.values()];
}
