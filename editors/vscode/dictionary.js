"use strict";

// Capture all selections before opening the picker. If composition or another
// edit moves the selection, dismiss the stale choice without touching text.
module.exports = async function insertWord(win) {
  const ed = win.activeTextEditor;
  if (ed?.document.languageId !== "jaba") return;
  const version = ed.document.version;
  const selections = ed.selections.slice();
  const item = await win.showQuickPick(
    require("./words.json").map(([key, word, meaning, example]) => ({
      detail: meaning + " · " + example,
      label: key,
      description: word,
    })),
    {
      matchOnDescription: true,
      matchOnDetail: true,
      placeHolder: "Roman Pashto · پښتو",
    },
  );
  if (!item || ed !== win.activeTextEditor || version !== ed.document.version)
    return;
  const current = ed.selections;
  if (
    current.length !== selections.length ||
    selections.some((s, i) => !s.isEqual(current[i]))
  )
    return;
  return ed.edit((e) => {
    for (const selection of selections) e.replace(selection, item.description);
  });
};
