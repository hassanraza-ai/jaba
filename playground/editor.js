import { candidates } from "./completions.js";
import {
  EditorView,
  Decoration,
  keymap,
  lineNumbers,
  highlightSpecialChars,
  highlightActiveLine,
  highlightActiveLineGutter,
  drawSelection,
} from "@codemirror/view";
import { EditorState, Prec, StateField } from "@codemirror/state";
import {
  history,
  isolateHistory,
  defaultKeymap,
  historyKeymap,
  indentLess,
  indentMore,
} from "@codemirror/commands";
import { searchKeymap, openSearchPanel } from "@codemirror/search";
import { setDiagnostics } from "@codemirror/lint";
import {
  autocompletion,
  completionStatus,
  acceptCompletion,
  closeBrackets,
  closeBracketsKeymap,
  startCompletion,
} from "@codemirror/autocomplete";
import {
  StreamLanguage,
  HighlightStyle,
  syntaxHighlighting,
  bracketMatching,
  indentUnit,
} from "@codemirror/language";
import { tags } from "@lezer/highlight";

// Label explicit direction controls without inserting text into the document.
// Joining characters and ordinary Pashto letters remain untouched.
const controls = highlightSpecialChars({
  specialChars: /[\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/gu,
  render(code) {
    const label = "U+" + code.toString(16).padStart(4, "0").toUpperCase();
    const marker = document.createElement("bdi");
    marker.className = "jaba-direction";
    marker.dir = "ltr";
    marker.textContent = label;
    marker.title = "Text direction control " + label;
    marker.setAttribute("role", "img");
    marker.setAttribute("aria-label", marker.title);
    return marker;
  },
});

// Isolate Pashto identifiers independently of punctuation. Use one
// direction for an entire quoted string so its words still read naturally.
// These ranges affect layout and cursor movement only, never file bytes.
function isolates(doc) {
  const ranges = [];
  const text = doc.toString();
  if (text.length > 65536) return Decoration.none;
  for (const m of text.matchAll(
    /#[^\n]*|"(?:[^"\\\n]|\\.)*"?|'(?:[^'\\\n]|\\.)*'?|[\p{L}\p{M}_\p{N}]+/gu,
  )) {
    if (!/\p{Script=Arabic}/u.test(m[0])) continue;
    const quoted = m[0].startsWith('"') || m[0].startsWith("'");
    const start = m.index + (quoted ? 1 : 0);
    const end =
      m.index + m[0].length - (quoted && m[0].endsWith(m[0][0]) ? 1 : 0);
    if (end > start)
      ranges.push(
        Decoration.mark({
          attributes: { dir: "auto", style: "unicode-bidi:isolate" },
          bidiIsolate: null,
        }).range(start, end),
      );
  }
  return Decoration.set(ranges);
}
const bidi = StateField.define({
  create: (state) => isolates(state.doc),
  update: (value, tr) => (tr.docChanged ? isolates(tr.newDoc) : value),
  provide: (f) => [
    EditorView.decorations.from(f),
    EditorView.bidiIsolatedRanges.from(f),
  ],
});
const keyword = new Set(
  "که نو ګنې او يا نه بدلېدونکی ټاکلے کار_وکړه ښکاره پټ واپس ودرېږه دوام د تر منفي وګوره په هر کښې راوړه نه پورې ورکړه جوړ_کړه انتخاب خاصيت عملي_کړه يا زيات کم دے برابر سره جمع ضرب بې_انتظاره".split(
    " ",
  ),
);
const builtin = new Set(
  "وليکه ولوله شمېر اوږدوالے مجموعه شته نشته کامياب غلطي نقل ليک شمېره اعشاري".split(
    " ",
  ),
);
const language = StreamLanguage.define({
  token(s) {
    if (s.eatSpace()) return null;
    if (s.match(/^#.*/)) return "comment";
    if (s.match(/^"(?:[^"\\]|\\.)*"?/) || s.match(/^'(?:[^'\\]|\\.)*'?/))
      return "string";
    if (s.match(/^\p{N}+(\.\p{N}+)?/u)) return "number";
    if (s.match(/^[\p{L}_][\p{L}\p{M}_\p{N}]*/u))
      return keyword.has(s.current())
        ? "keyword"
        : builtin.has(s.current())
          ? "typeName"
          : null;
    s.next();
    return null;
  },
  languageData: { commentTokens: { line: "#" } },
});
const syntax = syntaxHighlighting(
  HighlightStyle.define([
    { tag: tags.keyword, color: "var(--accent)", fontWeight: "bold" },
    { tag: tags.typeName, color: "var(--symbol)", fontWeight: "bold" },
    { tag: tags.number, color: "var(--number)" },
    { tag: tags.comment, color: "var(--muted)", fontStyle: "italic" },
    { tag: tags.string, color: "var(--str)" },
  ]),
);
function prefix(state) {
  const pos = state.selection.main.head;
  const line = state.doc.lineAt(pos);
  const before = line.text.slice(0, pos - line.from);
  const m = before.match(/[\p{L}_][\p{L}\p{M}\p{N}_]*$/u);
  if (!m || state.selection.main.from !== state.selection.main.to) return null;
  let quote = null;
  for (let i = 0; i < m.index; i++) {
    const c = before[i];
    if (quote) {
      if (c === "\\") i++;
      else if (c === quote) quote = null;
    } else if (c === "#") return null;
    else if (c === '"' || c === "'") quote = c;
  }
  return quote ? null : { from: line.from + m.index, word: m[0].toLowerCase() };
}
export function createEditor(words, onEdit, onMove, execute, find) {
  function options(ctx) {
    if (ctx.view?.compositionStarted) return null;
    const p = prefix(ctx.state);
    if (!p) return null;
    const local = candidates(ctx.state.doc, ctx.pos, p.word, p.from);
    const matches = words.filter(
      ([k, v]) => k.startsWith(p.word) || v.startsWith(p.word),
    );
    return {
      from: p.from,
      filter: false,
      options: [...local, ...matches
        .sort((a, b) => a[0].length - b[0].length)
        .map(([k, v]) => ({ label: k, detail: v, apply: v, type: "keyword" }))],
    };
  }
  const keys = [
    {
      key: "Mod-Enter",
      run: () => {
        execute();
        return true;
      },
    },
    { key: "Ctrl-Space", run: startCompletion },
    {
      key: "Tab",
      run: (view) => {
        if (view.compositionStarted) return false;
        const p = prefix(view.state);
        if (completionStatus(view.state) === "active" && acceptCompletion(view))
          return true;
        const exact =
          completionStatus(view.state) &&
          p &&
          words.find(([k]) => k === p.word);
        if (exact) {
          view.dispatch({
            userEvent: "input.complete",
            changes: {
              from: p.from,
              to: view.state.selection.main.head,
              insert: exact[1],
            },
          });
          return true;
        }
        if (!view.state.selection.main.empty) return indentMore(view);
        view.dispatch(view.state.replaceSelection("    "));
        return true;
      },
    },
    { key: "Shift-Tab", run: indentLess },
    {
      key: "Enter",
      run: (view) => {
        if (view.compositionStarted) return false;
        if (completionStatus(view.state) === "active" && acceptCompletion(view))
          return true;
        const s = view.state,
          line = s.doc.lineAt(s.selection.main.head),
          before = line.text.slice(0, s.selection.main.head - line.from);
        const extra =
          /(?:^|\s)نو\s*$|^ *(?:ګنې|تر څو |د هر |کار_وکړه |ښکاره کار_وکړه |جوړ_کړه |انتخاب |وګوره )/.test(
            before,
          )
            ? "    "
            : "";
        view.dispatch(
          s.replaceSelection("\n" + before.match(/^ */)[0] + extra),
          { scrollIntoView: true },
        );
        return true;
      },
    },
  ];
  const state = (doc, source) =>
    EditorState.create({
      doc,
      extensions: [
        lineNumbers(),
        controls,
        bidi,
        highlightActiveLine(),
        highlightActiveLineGutter(),
        history(),
        drawSelection(),
        EditorView.lineWrapping,
        EditorView.contentAttributes.of({
          "aria-label": "Jaba source",
          spellcheck: "false",
          autocapitalize: "off",
          dir: "ltr",
        }),
        EditorState.tabSize.of(4),
        indentUnit.of("    "),
        Prec.highest(keymap.of(source ? keys : [keys[0]])),
        // A queued completion callback may run just after opening a data tab.
        // Keep the same state field there, with no sources or typing trigger.
        autocompletion({
          override: source ? [options] : [],
          activateOnTyping: source,
          activateOnTypingDelay: 80,
          icons: false,
        }),
        source
          ? [
              EditorState.transactionExtender.of((tr) =>
                tr.isUserEvent("input.complete")
                  ? { annotations: isolateHistory.of("full") }
                  : null,
              ),
              language,
              syntax,
              bracketMatching(),
              closeBrackets(),
            ]
          : [],
        keymap.of([
          ...closeBracketsKeymap,
          ...defaultKeymap,
          ...historyKeymap,
          ...searchKeymap,
        ]),
        EditorView.updateListener.of((u) => {
          if (u.docChanged) onEdit(u.state.doc.toString());
          if (u.selectionSet || u.docChanged) onMove(u.state);
        }),
      ],
    });
  const editor = new EditorView({
    state: state("", true),
    parent: document.querySelector("#code"),
  });
  find.onclick = () => {
    openSearchPanel(editor);
  };
  return {
    show(doc, source, previous) {
      editor.setState(previous || state(doc, source));
      onMove(editor.state);
    },
    snapshot: () => editor.state,
    focus: () => editor.focus(),
    suggestions() {
      const state = editor.state, pos = state.selection.main.head;
      const list = options({ state, pos, view: editor });
      if (!list) return [];
      return list.options.map(({ label, detail, apply }) => ({
        label, detail,
        choose() {
          if (editor.state.doc !== state.doc) return;
          const insert = apply || label;
          editor.dispatch({
            changes: { from: list.from, to: pos, insert },
            selection: { anchor: list.from + insert.length },
            scrollIntoView: true,
            userEvent: "input.complete",
          });
          editor.focus();
        },
      }));
    },
    fix(from, to, text) {
      editor.dispatch({ changes: { from, to, insert: text }, userEvent: "input.complete" });
      editor.focus();
    },
    insert(value) {
      editor.dispatch(editor.state.replaceSelection(value), {
        scrollIntoView: true,
      });
      editor.focus();
    },
    replace(text) {
      editor.dispatch({
        changes: { from: 0, to: editor.state.doc.length, insert: text },
      });
      editor.focus();
    },
    mark(line, col, msg, focus) {
      const s = editor.state,
        row = s.doc.line(Math.max(1, Math.min(line, s.doc.lines)));
      const pos =
        row.from + [...row.text].slice(0, Math.max(0, col - 1)).join("").length;
      const end = Math.min(
        row.to,
        pos + ([...row.text.slice(pos - row.from)][0]?.length || 0),
      );
      editor.dispatch(
        setDiagnostics(
          s,
          msg ? [{ from: pos, to: end, severity: "error", message: msg }] : [],
        ),
      );
      if (focus) {
        editor.dispatch({ selection: { anchor: pos }, scrollIntoView: true });
        editor.focus();
      }
    },
  };
}
