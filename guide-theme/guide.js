const input = document.querySelector('#q');
const results = document.querySelector('#results');
input.addEventListener('input', () => {
  results.replaceChildren();
  const q = input.value.trim().normalize().toLowerCase();
  if (!q) return;
  for (const [url, title, body] of window.guide) {
    if (!body.normalize().toLowerCase().includes(q)) continue;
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
