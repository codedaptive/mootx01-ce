// Removes every child of node.
export function atlasClear(node) {
  while (node.firstChild) node.removeChild(node.firstChild);
}
