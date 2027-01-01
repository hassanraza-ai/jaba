const input = document.querySelector('#q');
const results = document.querySelector('#results');
input.addEventListener('input', () => {
  results.replaceChildren();
  const q = input.value.trim().normalize().toLowerCase();
  if (!q) return;
  // Put a page that introduces a term before an incidental later mention.
  const matches = window.guide
    .map(([url, title, body]) => [url, title, body.normalize().toLowerCase().indexOf(q)])
    .filter(([, , position]) => position >= 0)
    .sort((a, b) => a[2] - b[2]);
  for (const [url, title] of matches) {
    const item = document.createElement('li');
    const link = document.createElement('a');
    link.href = url;
    link.textContent = title;
    item.append(link);
    results.append(item);
  }
  if (!results.children.length) results.textContent = 'No results · څه پيدا نه شول';
});
for (const block of document.querySelectorAll('pre')) {
  const button = document.createElement('button');
  button.textContent = 'Copy';
  const code = block.querySelector('code');
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(code.textContent);
      button.textContent = 'Copied';
    } catch {
      const range = document.createRange();
      range.selectNodeContents(code);
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      button.textContent = 'Press Ctrl+C';
    }
  };
  block.before(button);
}

// On narrow screens each project or assessment row reads as one short entry.
// Derive labels from the table so edits and translations stay in sync.
for (const table of document.querySelectorAll('[data-guide="status"] table')) {
  const headings = Array.from(table.tHead.rows[0].cells, cell => cell.textContent);
  for (const row of table.tBodies[0].rows) {
    for (const cell of row.cells) cell.dataset.label = headings[cell.cellIndex];
  }
  table.classList.add('entries');
}
