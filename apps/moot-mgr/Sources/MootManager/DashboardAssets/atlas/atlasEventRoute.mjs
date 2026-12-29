// Where a live event goes. selected holds the selected estates' ids in lower
// case; loaded(estate, drawerId) is true when that drawer is on an open shelf.
// "ring": a capture of a loaded drawer (rings it and gets a feed line);
// "line": any other event of a loaded drawer (a feed line only);
// "notLoaded": a selected estate's event whose drawer is absent or not loaded
// (counted in the feed header); "elsewhere": any other estate (counted as +N).
export function atlasEventRoute(ev, selected, loaded) {
  if (typeof ev.estate !== "string" || !selected.has(ev.estate.toLowerCase())) return "elsewhere";
  if (ev.drawerId == null || !loaded(ev.estate, ev.drawerId)) return "notLoaded";
  return ev.kind === "capture" ? "ring" : "line";
}
