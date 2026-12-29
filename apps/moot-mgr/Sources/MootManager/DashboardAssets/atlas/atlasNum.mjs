// A count as the page shows it ("12,345"), or "n/a" when it is not a finite number.
export function atlasNum(n) {
  return Number.isFinite(n) ? n.toLocaleString("en-US") : "n/a";
}
