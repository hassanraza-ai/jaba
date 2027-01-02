import { capabilities } from "./capabilities.js";
import "./offline.js";
import "../icons.js";
import { language, translate, exercise } from "../language.js";
import { manifest, valid, validate } from "./archive.js";
import { loadProject, persist, projects } from "./projects.js";
import { createEditor } from "../editor.js";
import { lessons } from "../lessons.js";
import { zipSync, strToU8 } from "fflate";
const $ = (id) => document.getElementById(id);
const lesson = $("lesson"),
  output = $("output"),
  stdin = $("stdin");
const keys = Object.keys(lessons),
  main = "main.jaba",
  storage = "jaba.practice.v1.";
const enc = new TextEncoder();
const breakpoints = new Map();
let project, id,
  file,
  files,
  examples,
  catalog,
  words,
  module,
  editor,
  active,
  timer,
  notice,
  step = 0,
  fault,
  history = new Map();

const get = (k) => {
  try {
    return localStorage.getItem(storage + k);
  } catch {
    return null;
  }
};
function put(k, v) {
  try {
    localStorage.setItem(storage + k, v);
    return true;
  } catch {
    return false;
  }
}
function show(message) {
  $("toast").textContent = translate(message);
  $("toast").hidden = false;
  clearTimeout(notice);
  notice = setTimeout(() => ($("toast").hidden = true), 3400);
}
function button(text, action) {
  const b = document.createElement("button");
  b.textContent = text;
  b.onclick = action;
  return b;
}
function label(id, s) {
  $(id).dataset.original = s;
  $(id).textContent = translate(s);
}
function instructions() {
  const [title, goal, hint] = exercise(id, lessons[id]);
  $("topic").textContent = project?.title || title;
  $("goal").textContent = goal;
  $("help").textContent = hint;
  label("next", id === "blank" ? "First lesson →" : "Next lesson →");
}
function switchLanguage(mode) {
  language(mode);
  $("language").lang = mode === "en" ? "ps" : "en";
  for (const k of ["state", "saved"]) label(k, $(k).dataset.original || "");
  for (const [i, key] of keys.entries()) {
    lesson.options[i].textContent = String(i + 1).padStart(2, "0") + " · " + exercise(key, lessons[key])[0];
  }
  if (id) {
    instructions();
    move(editor.snapshot());
  }
}
$("language").onclick = () => {
  const mode = document.documentElement.lang === "ps" ? "en" : "ps";
  put("language", mode);
  switchLanguage(mode);
};
function status(s, kind = "idle") {
  label("state", s);
  $("state").dataset.kind = kind;
}
function tab(name) {
  for (const [b, section] of [
    ["outTab", "result"],
    ["inTab", "inputs"],
    ["fileTab", "generated"],
  ]) {
    $(b).setAttribute("aria-pressed", b === name);
    $(section).hidden = b !== name;
  }
}
for (const t of ["outTab", "inTab", "fileTab"])
  $(t).onclick = () => {
    tab(t);
    if (t === "inTab") stdin.focus();
  };
function snapshot() {
  return { files: { ...files }, stdin: stdin.value };
}
function save() {
  if (project) {
    const row = project;
    label("saved", "Saving…");
    persist(row, snapshot()).then((recovered) => {
      if (row !== project) return;
      label("saved", "Saved locally");
      if (recovered) {
        window.history.replaceState(null, "", "#" + row.key);
        $("topic").textContent = row.title;
        show("Another tab saved first. Your edits are in a recovered copy.");
      }
    }).catch(() => {
      if (row === project) label("saved", "Unsaved");
      show("Not saved. Check the size limit or download your project.");
    });
    return;
  }
  const ok = put(id, JSON.stringify({ files, stdin: stdin.value }));
  label("saved", ok ? "Saved locally" : "Unsaved");
  if (!ok) show("Storage unavailable. Download your work before leaving.");
}
function stop() {
  clearTimeout(timer);
  active?.terminate();
  active = null;
  $("run").hidden = false;
  $("stop").hidden = true;
}
function clear() {
  stop();
  step = 0;
  fault = null;
  output.textContent = "";
  capabilities([], catalog, go);
  $("duration").textContent = "";
  $("variables").textContent = "";
  $("jump").hidden = true;
  $("quickFix").hidden = true;
  $("frames").replaceChildren();
  $("generated").textContent = "No data files yet. Use + to add one.";
  status("Ready");
}
function changed() {
  if (fault) queueMicrotask(() => editor.mark(1, 1, null, false));
  clear();
  save();
  status("Edited · run again");
}
function changeFile(name) {
  if (file && files[file] != null) history.set(file, editor.snapshot());
  if (active) clear();
  file = name;
  $("tabs").replaceChildren(
    ...Object.keys(files).map((n) => {
      const b = button(n, () => changeFile(n));
      b.setAttribute("aria-pressed", n === file);
      return b;
    }),
  );
  $("tabs")
    .querySelector("[aria-pressed=true]")
    .scrollIntoView({ block: "nearest", inline: "nearest" });
  $("remove").hidden = file === main;
  $("complete").disabled = $("format").disabled = !file.endsWith(".jaba");
  editor.show(files[file], file.endsWith(".jaba"), history.get(file));
  editor.mark(1, 1, null, false);
}
function choose(name, reset = false, row = null) {
  project = row;
  $("reset").hidden = !!row;
  clear();
  id = lesson.value = name;
  try {
    window.history.replaceState(null, "", "#" + (row?.key || name));
  } catch {}
  file = null;
  history.clear();
  breakpoints.clear();
  const [, , , , , input = "", extras = {}] =
    lessons[id];
  let draft;
  try {
    draft = row?.draft || JSON.parse(get(id));
  } catch {}
  if (reset) {
    draft = null;
    try {
      localStorage.removeItem(storage + id);
    } catch {}
  }
  files = draft?.files || { [main]: examples[id], ...extras };
  if (!draft && id === "school") files["حساب.jaba"] = examples.module;
  stdin.value = draft?.stdin ?? input;
  label("saved", draft ? "Saved locally" : "");
  instructions();
  $("hint").setAttribute("aria-expanded", "false");
  $("help").hidden = true;
  $("number").textContent =
    String(keys.indexOf(id) + 1).padStart(2, "0") + " / " + keys.length;
  changeFile(main);
  if (reset) editor.focus();
  tab("outTab");
  if (!draft && id !== "blank") execute();
  else status(draft ? "Draft restored · press Run" : "Ready");
}
function move(s) {
  const pos = s.selection.main.head,
    line = s.doc.lineAt(pos);
  $("position").textContent =
    (document.documentElement.lang === "ps" ? "کرښه " : "Ln ") +
    line.number +
    (document.documentElement.lang === "ps" ? "   توری " : "   Col ") +
    ([...line.text.slice(0, pos - line.from)].length + 1);
}
function download(name, text) {
  const url = URL.createObjectURL(
    new Blob([text], {
      type: name.endsWith(".zip")
        ? "application/zip"
        : "text/plain;charset=utf-8",
    }),
  );
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 15000);
}
function go(loc, focus = true) {
  if (!Object.hasOwn(files, loc.name)) return;
  if (file !== loc.name) {
    if (!focus) return;
    changeFile(loc.name);
  }
  editor.mark(loc.line, loc.col, loc.error, focus);
}
function finish(result, mode, start) {
  stop();
  $("duration").textContent = Math.round(performance.now() - start) + " ms";
  if (result.formatted != null) {
    if (files[file] !== result.formatted) editor.replace(result.formatted);
    status("Formatted", "ok");
    return;
  }
  const { error, paused } = result;
  capabilities(result.calls, catalog, go);
  output.textContent = (result.output || "") + (error || "");
  $("generated").replaceChildren();
  for (const [name, text] of Object.entries(result.files || {})) {
    if (!valid(name)) continue;
    $("generated").append(button(name + " ↓", () => download(name, text)));
  }
  if (!$("generated").childElementCount)
    $("generated").textContent =
      "No data files. Add a CSV, JSON or text file using +.";
  if (error) {
    status("غلطي · Error", "error");
    const m = error.match(/^(?:src\/)?([^:\n]+\.jaba):(\d+):(\d+)/);
    if (m) {
      fault = {
        name: m[1],
        line: +m[2],
        col: +m[3],
        error: error.split("\n")[0],
      };
      $("jump").hidden = false;
      go(fault, false);
    }
    if (result.first) offerFix(JSON.parse(result.first));
    if (error.includes("J6502"))
      $("variables").textContent = "Choose Native tools above to continue.";
  } else if (paused) {
    step = paused.step + 1;
    status("Paused · line " + paused.line);
    function inspect(frame) {
      go({ name: frame.path.replace(/^src\//, ""), line: frame.line, col: frame.column });
      $("variables").textContent =
        "Before line " + frame.line + " · " + frame.path + "\n" +
        frame.vars.map(([k, v]) => k + " = " + v).join("\n");
    }
    $("frames").replaceChildren(...paused.stack.map((frame, index) =>
      button("#" + index + " · " + frame.path + " · " + frame.line, () => inspect(frame)),
    ));
    inspect(paused.stack[0]);
  } else {
    step = 0;
    const target = lessons[id][4];
    const solved =
      mode === "run" && target && result.output?.trimEnd() === target;
    status(
      solved
        ? "✓ Target reached"
        : mode === "check"
          ? "Checked"
          : "بشپړ شو · Finished",
      "ok",
    );
  }
}
function execute(mode = "run") {
  if (!module) return;
  const oldStep = step;
  clear();
  tab("outTab");
  editor.mark(1, 1, null, false);
  if (mode === "step" || mode === "continue") step = oldStep;
  const start = performance.now();
  const request = {
    mode,
    file,
    files,
    stdin: stdin.value,
    step: ["step", "continue"].includes(mode) ? step : null,
    breakpoints: mode === "continue" ? [...breakpoints.values()] : null,
  };
  const bytes = enc.encode(JSON.stringify(request));
  if (
    bytes.length > 524288 ||
    enc.encode(stdin.value).length > 65536 ||
    Object.values(files).reduce((s, t) => s + enc.encode(t).length, 0) > 65536
  ) {
    finish({ error: "J6501 — 64 KiB per project or input" }, mode, start);
    return;
  }
  status("چلېږي · Running");
  $("run").hidden = true;
  $("stop").hidden = false;
  const worker = (active = new Worker("worker.js"));
  const done = (r) => {
    if (active === worker) finish(r, mode, start);
  };
  timer = setTimeout(
    () => done({ error: "J6501 — وخت ختم شو · 3 seconds" }),
    3000,
  );
  worker.onmessage = (e) => done(e.data);
  worker.onerror = () => done({ error: "J6501 — Worker stopped" });
  worker.postMessage({ module, bytes });
}
for (const mode of ["run", "format", "step", "check"])
  $(mode).onclick = () => execute(mode);
$("stop").onclick = () => {
  clear();
  status("Stopped");
  editor.focus();
};
$("clear").onclick = () => {
  clear();
  tab("outTab");
  editor.mark(1, 1, null, false);
};
$("jump").onclick = () => go(fault);
stdin.oninput = changed;
lesson.onchange = () => choose(lesson.value);
$("next").onclick = () => choose(keys[(keys.indexOf(id) + 1) % keys.length]);
$("hint").onclick = () => {
  $("help").hidden = !$("help").hidden;
  $("hint").setAttribute("aria-expanded", !$("help").hidden);
};
$("reset").onclick = () => {
  if (confirm(translate("Reset this lesson and discard its local edits?")))
    choose(id, true);
};
$("download").onclick = () => download(file, files[file]);
$("zip").onclick = () => {
  try {
    validate(files, stdin.value);
  } catch {
    return show("Check file names and the 64 KiB limits before exporting.");
  }
  const entries = {
    "practice/jaba.toml": strToU8(manifest),
    "practice/stdin.txt": strToU8(stdin.value),
  };
  for (const [n, src] of Object.entries(files)) {
    if (!valid(n)) return show("Invalid filename");
    entries["practice/" + (n.endsWith(".jaba") ? "src/" : "") + n] =
      strToU8(src);
  }
  download("practice.zip", zipSync(entries));
};
function add(n, text) {
  if (!valid(n))
    return "Use an optional folder/ and a name ending in .jaba, .txt, .json, .csv, .toml or .md. stdin.txt and jaba.toml are reserved.";
  if (Object.keys(files).length >= 32) return "Limit of 32 files.";
  if (Object.keys(files).some((x) => x.toLowerCase() === n.toLowerCase()))
    return "That file already exists.";
  files[n] = text;
  changeFile(n);
  changed();
}
$("newFile").onsubmit = (e) => {
  e.preventDefault();
  const msg = add($("filename").value.trim().normalize(), "");
  if (msg) $("fileError").textContent = msg;
  else $("addDialog").close();
};
$("add").onclick = () => {
  $("filename").value = "";
  $("fileError").textContent = "";
  $("addDialog").showModal();
};
$("cancel").onclick = () => $("addDialog").close();
$("open").onclick = () => $("upload").click();
$("upload").onchange = async (e) => {
  const f = e.target.files[0];
  e.target.value = "";
  if (!f) return;
  const destination = files;
  if (f.size > 65536) return show("Choose a file under 64 KiB.");
  let text;
  try {
    text = new TextDecoder("utf-8", { fatal: true }).decode(
      await f.arrayBuffer(),
    );
  } catch {
    return show("Use UTF-8 text.");
  }
  // A user may have changed lessons while the browser was reading the file.
  if (files !== destination) return;
  const replacing = f.name.endsWith(".jaba") &&
    confirm("Use this file as main.jaba? Cancel adds it as a module.");
  const name = replacing ? main : f.name.normalize();
  const total = Object.entries(files).reduce((size, [key, src]) =>
    size + (replacing && key === main ? 0 : enc.encode(src).length), enc.encode(text).length);
  if (total > 65536) return show("The project would exceed 64 KiB. No files changed.");
  if (replacing) {
    if (files[main] && !confirm("Replace main.jaba in this lesson?")) return;
    changeFile(main);
    editor.replace(text);
  } else {
    const msg = add(name, text);
    if (msg) show(msg);
  }
};
$("remove").onclick = () => {
  if (file === main || !confirm("Remove " + file + "?")) return;
  for (const [key, point] of breakpoints) if (point.file === file) breakpoints.delete(key);
  delete files[file];
  history.delete(file);
  changeFile(main);
  changed();
};
function offerFix(d) {
  if (d.code !== "J1001" || d.suggestions.length !== 1) return;
  const match = d.suggestions[0].match(/^ستا مطلب «([^»]+)» دے؟$/u);
  const name = d.path.replace(/^src\//, "");
  if (!match || !Object.hasOwn(files, name)) return;
  const original = files[name], bytes = enc.encode(original);
  const decode = (part) => new TextDecoder().decode(part);
  const token = decode(bytes.slice(d.start, d.end));
  if (!token || !d.message.includes("«" + token + "»")) return;
  const from = decode(bytes.slice(0, d.start)).length;
  const fix = $("quickFix");
  fix.textContent = token + " → " + match[1];
  fix.hidden = false;
  fix.onclick = () => {
    if (files[name] !== original) return;
    if (name !== file) changeFile(name);
    editor.fix(from, from + token.length, match[1]);
  };
}
function listBreakpoints() {
  $("points").replaceChildren(...[...breakpoints].map(([key, point]) =>
    button(point.file + " · " + point.line + " ×", () => {
      breakpoints.delete(key);
      listBreakpoints();
    }),
  ));
  $("continue").disabled = !breakpoints.size;
}
$("debug").onclick = () => {
  const state = editor.snapshot();
  $("lineNumber").value = state.doc.lineAt(state.selection.main.head).number;
  $("lineNumber").max = state.doc.lines;
  $("debugFile").textContent = file;
  $("setPoint").disabled = !file.endsWith(".jaba");
  $("commandResult").textContent = "";
  listBreakpoints();
  $("debugDialog").showModal();
};
$("pointForm").onsubmit = (event) => {
  event.preventDefault();
  const line = $("lineNumber").valueAsNumber;
  if (!file.endsWith(".jaba") || !Number.isInteger(line)) return;
  if (breakpoints.size >= 64) return show("Limit of 64 breakpoints.");
  breakpoints.set(file + ":" + line, { file, line });
  listBreakpoints();
};
function dispatch(mode) {
  $("debugDialog").close();
  execute(mode);
}
$("continue").onclick = () => dispatch("continue");
$("commandForm").onsubmit = (event) => {
  event.preventDefault();
  const command = $("command").value.trim().replace(/^jaba\s+/, "");
  const actions = new Map([
    ["wachalawa", "run"], ["وچلوه", "run"], ["wagora", "check"],
    ["وګوره", "check"], ["step", "step"],
  ]);
  if (actions.has(command)) dispatch(actions.get(command));
  else $("commandResult").textContent = command === "help"
    ? "jaba wachalawa · jaba wagora · step"
    : "Unavailable in practice. Use Native tools for host commands.";
};
function dictionary() {
  const q = $("query").value.trim().toLowerCase().replace(/[ -]/g, "_");
  $("choices").replaceChildren(
    ...words
      .filter(([k, v]) => k.includes(q) || v.includes(q))
      .map(([k, v]) => {
        const b = button(k, () => {
          $("dictionary").close();
          editor.insert(v);
        });
        const label = document.createElement("b");
        label.textContent = v;
        b.append(label);
        return b;
      }),
  );
  const count = $("choices").childElementCount;
  $("matches").textContent = count + (document.documentElement.lang === "ps" ? " ټکي" : " matches");
}
// Use explicit controls for touch. A virtual keyboard may obscure the
// floating completion tooltip or dismiss it between focus and a tap.
$("complete").onclick = () => {
  const items = editor.suggestions();
  if (!items.length) return $("words").click();
  const dialog = $("suggestions");
  $("options").replaceChildren(...items.map(item => {
    const option = button(item.label, () => {
      dialog.close();
      item.choose();
    });
    if (item.detail) {
      const extra = document.createElement("bdi");
      extra.textContent = item.detail;
      option.append(extra);
    }
    return option;
  }));
  dialog.showModal();
  $("options").firstElementChild.focus();
};
$("order").onclick = () => {
  const s = editor.snapshot();
  const line = s.doc.lineAt(s.selection.main.head).text;
  const items = document.createDocumentFragment();
  // Read in source order. Expose bidi controls instead of interpreting them.
  for (const [word] of line.matchAll(/#[^\n]*|"(?:[^"\\\n]|\\.)*"?|'(?:[^'\\\n]|\\.)*'?|[\p{L}\p{M}_\p{N}]+|==|!=|<=|>=|->|\S/gu)) {
    const li = document.createElement("li");
    const token = document.createElement("bdi");
    token.textContent = word.replace(/\p{Bidi_Control}/gu,
      ch => "[U+" + ch.codePointAt(0).toString(16).toUpperCase().padStart(4, "0") + "]");
    li.append(token);
    items.append(li);
  }
  $("tokens").replaceChildren(items);
  $("orderView").showModal();
};
$("query").oninput = dictionary;
$("words").onclick = () => {
  $("query").value = "";
  dictionary();
  $("dictionary").showModal();
  $("query").focus();
};
$("native").onclick = $("limits").onclick = () => $("details").showModal();
$("theme").onclick = () =>
  put(
    "theme",
    document.documentElement.classList.toggle("dark") ? "dark" : "light",
  );
document.documentElement.classList.toggle("dark", get("theme") === "dark");
async function load(url) {
  const r = await fetch(url);
  if (!r.ok) throw Error(url);
  return r;
}
async function init() {
  $("language").disabled = true;
  for (const b of document.querySelectorAll("main button,#zip"))
    b.disabled = true;
  try {
    const [wasm, presets, dict, inventory] = await Promise.all([
      load("jaba.wasm")
        .then((r) => r.arrayBuffer())
        .then((b) => WebAssembly.compile(b)),
      load("examples.json").then((r) => r.json()),
      load("words.txt").then((r) => r.text()),
      load("catalog.json").then((r) => r.json()),
    ]);
    if (WebAssembly.Module.imports(wasm).length)
      throw Error("Unexpected imports");
    catalog = inventory.entries;
    module = wasm;
    examples = presets;
    words = dict
      .trim()
      .split("\n")
      .map((x) => x.trim().split(/\s+/));
    editor = createEditor(
      words,
      (text) => {
        files[file] = text;
        changed();
      },
      move,
      () => execute(),
      $("find"),
    );
    lesson.replaceChildren(
      ...keys.map(
        (k, i) =>
          new Option(
            String(i + 1).padStart(2, "0") + "  ·  " + lessons[k][0],
            k,
          ),
      ),
    );
    for (const b of document.querySelectorAll("main button,#zip"))
      b.disabled = false;
    switchLanguage(get("language") || "ps");
    $("language").disabled = lesson.disabled = false;
    const initial = location.hash.slice(1);
    projects(snapshot, (row) => choose("blank", false, row), () => project, show);
    const row = loadProject(initial);
    if (row) choose("blank", false, row);
    else choose(keys.includes(initial) ? initial : "score");
  } catch (e) {
    status("Loading failed · Reload", "error");
    output.textContent = "Could not load the practice files. Reload this page.";
    console.error(e);
  }
}
init();
