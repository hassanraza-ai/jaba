// Calls come from the checked program, including aliases and unexecuted branches.
// A local name that looks like a library function must not produce a host warning.
export function capabilities(calls, catalog, go) {
  const box = document.getElementById("capabilities");
  box.replaceChildren();
  box.hidden = !calls?.length;
  if (box.hidden) return;
  const ps = document.documentElement.lang === "ps";
  const summary = document.createElement("summary");
  const native = calls.filter(c => catalog[c.id]?.capability === "native").length;
  summary.textContent = (ps ? "د کتابتون کارونه" : "Library calls") + " · " + calls.length;
  if (native) summary.textContent += " · " + native + (ps ? " په کمپيوټر" : " native only");
  box.open = native > 0;
  box.append(summary);
  for (const call of calls) {
    const row = catalog[call.id];
    if (row?.module !== call.module || row?.name !== call.name) {
      box.append("Catalog mismatch. Update the offline copy.");
      continue;
    }
    const item = document.createElement("div");
    const jump = document.createElement("button");
    const name = call.path.replace(/^src\//, "");
    jump.textContent = [name, call.line, call.column].join(":");
    jump.onclick = () => go({name, line: call.line, col: call.column});
    const link = document.createElement("a");
    link.href = "catalog.html" + row.exampleLink;
    link.rel = "noopener";
    link.target = "_blank";
    link.textContent = row.module + "." + row.name + " ↗";
    const hint = document.createElement("p");
    hint.dir = "auto";
    hint.textContent = ps ? row.practicePs + " · " + row.note : row.note;
    item.append(jump, link, hint);
    box.append(item);
  }
}
