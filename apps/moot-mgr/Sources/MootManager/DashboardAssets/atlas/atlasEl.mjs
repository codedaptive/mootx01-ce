// A new element with an optional class and text (set as textContent, never as HTML).
export function atlasEl(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text != null) node.textContent = text;
  return node;
}
