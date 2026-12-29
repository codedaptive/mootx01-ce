// An ISO-8601 time as the page shows it ("2026-11-02 08:15 UTC"), or "n/a"
// when it is absent or does not parse.
export function atlasDate(ts) {
  const ms = Date.parse(ts);
  return Number.isFinite(ms) ? new Date(ms).toISOString().slice(0, 16).replace("T", " ") + " UTC" : "n/a";
}
