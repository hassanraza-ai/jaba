import { translate } from "../language.js";
import { readBundle, validate } from "./archive.js";

const prefix = "jaba.project.v1.";
const $ = (id) => document.getElementById(id);

export function loadProject(key) {
  try {
    if (!/^p-[a-f0-9-]{36}$/.test(key)) return null;
    const raw = localStorage.getItem(prefix + key);
    const draft = JSON.parse(raw);
    if (typeof draft.title !== "string") return null;
    validate(draft.files, draft.stdin);
    return { key, raw, title: draft.title, draft };
  } catch {
    return null;
  }
}
function create(title, draft) {
  validate(draft.files, draft.stdin);
  const key = "p-" + crypto.randomUUID();
  const raw = JSON.stringify({ ...draft, title });
  localStorage.setItem(prefix + key, raw);
  return { key, raw, title, draft };
}

// Serialize writes across tabs and compare the exact snapshot this tab opened.
// A stale edit gets its own ID, even if the title is identical.
export async function persist(row, draft) {
  validate(draft.files, draft.stdin);
  if (!navigator.locks) throw Error("Use Save a copy in Projects.");
  return navigator.locks.request(prefix + "save", () => {
    if (localStorage.getItem(prefix + row.key) !== row.raw) {
      Object.assign(row, create(row.title + " · recovered", draft));
      return true;
    }
    const raw = JSON.stringify({ ...draft, title: row.title });
    localStorage.setItem(prefix + row.key, raw);
    row.raw = raw;
    row.draft = draft;
    return false;
  });
}

export function projects(snapshot, open, current, show) {
  const dialog = $("projectDialog");
  const message = $("projectMessage");
  const name = $("projectName");
  const preview = $("preview");
  const submit = $("saveProject");
  let pending, generation = 0;
  function clear() {
    generation++;
    pending = null;
    preview.textContent = "";
    message.textContent = "";
    submit.textContent = translate("Save a copy");
    submit.disabled = false;
    $("cancelImport").hidden = true;
    $("bundle").value = "";
  }
  function select(row) {
    dialog.close();
    open(row);
  }
  $("projects").onclick = () => {
    clear();
    name.value = current()?.title || "";
    const list = $("projectList");
    list.replaceChildren();
    try {
      for (const k of Object.keys(localStorage).filter((k) => k.startsWith(prefix))) {
        const row = loadProject(k.slice(prefix.length));
        if (!row) continue;
        const item = document.createElement("button");
        item.textContent = row.title;
        item.onclick = () => {
          const fresh = loadProject(row.key);
          if (fresh) select(fresh);
          else message.textContent = translate("Project unavailable.");
        };
        list.append(item);
      }
    } catch {
      message.textContent = translate("Storage unavailable. Download your work instead.");
    }
    dialog.showModal();
  };
  $("cancelImport").onclick = clear;
  dialog.addEventListener("close", clear);
  $("bundle").onchange = async (event) => {
    const file = event.target.files[0];
    clear();
    if (!file) return;
    const token = generation;
    submit.disabled = true;
    $("cancelImport").hidden = false;
    try {
      if (file.size > 196608) throw Error("ZIP too large.");
      const draft = await readBundle(new Uint8Array(await file.arrayBuffer()));
      if (token !== generation) return;
      pending = draft;
      preview.textContent = Object.keys(draft.files).sort().join("\n");
      message.textContent = translate("Review the files. Import creates a separate local copy.");
      name.value = file.name.replace(/\.zip$/i, "").slice(0, 60);
      submit.textContent = translate("Import as new project");
      submit.disabled = false;
    } catch {
      if (token === generation)
        message.textContent = translate("Cannot import this ZIP. Use an unmodified playground export.");
    }
  };
  $("projectForm").onsubmit = (e) => {
    e.preventDefault();
    if (submit.disabled) return;
    const title = name.value.normalize().trim();
    if (!title || title.length > 80) {
      message.textContent = translate("Enter a project name up to 80 characters.");
      return;
    }
    try {
      select(create(title, pending || snapshot()));
    } catch {
      message.textContent = translate("Could not save. Check size and browser storage.");
    }
  };
  window.addEventListener("storage", (event) => {
    const row = current();
    if (row && event.key === prefix + row.key && event.newValue !== row.raw)
      show("Changed in another tab. Editing here will create a recovered copy.");
  });
}
