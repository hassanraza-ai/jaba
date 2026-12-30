const paths = {
  book: "M12 6q-4-3-10-1v14q6-2 10 1 4-3 10-1V5q-6-2-10 1v14",
  terminal: "M4 5l7 7-7 7m9-1h7",
  moon: "M20 14A9 9 0 0 1 10 3a9 9 0 1 0 10 11Z",
  layers: "m2 7 10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5",
  format: "M3 5h18M7 10h10M7 15h14M3 20h12",
  check: "m4 12 5 5L20 6",
  step: "M5 5l10 7-10 7zM19 5v14",
  play: "M6 4l13 8-13 8z",
  stop: "M5 5h14v14H5z",
  plus: "M5 12h14M12 5v14",
  folder: "M2 19V5h7l3 3h9v11zM2 12h19",
  download: "M12 3v12m-5-5 5 5 5-5M4 15v5h16v-5",
  reset: "M3 4v6h6M3 10a9 9 0 1 1 2 8",
  search: "M16 16l5 5M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0",
  keyboard:
    "M2 5h20v14H2zM6 9h.1m4 0h.1m4 0h.1m4 0h.1M6 12h.1m4 0h.1m4 0h.1m4 0h.1M8 15h8",
  trash: "M3 6h18m-12 0V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7",
  target:
    "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M17 12a5 5 0 1 1-10 0 5 5 0 0 1 10 0M12 12h.1",
  bulb: "M9 21h6m-6-4v-1a7 7 0 1 1 6 0v1z",
};
for (const el of document.querySelectorAll("[data-icon]")) {
  const n = el.dataset.icon;
  el.insertAdjacentHTML(
    "afterbegin",
    '<svg width="17" height="17" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.85" stroke-linejoin="round" stroke-linecap="round" fill="' +
      (n === "play" ? "currentColor" : "none") +
      '" aria-hidden="true"><path d="' +
      paths[n] +
      '"/></svg>',
  );
}
