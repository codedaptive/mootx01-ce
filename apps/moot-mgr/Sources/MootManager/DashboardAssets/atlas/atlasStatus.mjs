// The stage's status line (loading progress and errors); empty text hides it.
export function atlasStatus(a, text) {
  a.el.status.textContent = text;
  a.el.status.hidden = !text;
}
