import { atlasDisplayName } from "./atlasDisplayName.mjs";

const KINDS = new Set(["capture", "think"]);

// The feed line { text, tone } for a live event { ts, kind, nounType, estate,
// dropbox, drawerId? }. lookup.estate(id) is the estate row or null;
// lookup.drawer(estate, drawerId) is the loaded wire drawer or null. The text
// is the event kind, the estate's display name and the drawer's display text,
// never an id and never a wing or room name (the event names no container).
// tone is the kind when the wire defines it, else "other".
export function atlasEventLine(ev, lookup) {
  const tone = KINDS.has(ev.kind) ? ev.kind : "other";
  const estate = lookup.estate(ev.estate);
  const drawer = ev.drawerId == null ? null : lookup.drawer(ev.estate, ev.drawerId);
  const segments = [estate ? atlasDisplayName(estate, "estate").text : "unknown estate",
    drawer ? atlasDisplayName(drawer, "drawer").text : "drawer not loaded"];
  return { text: `${tone === "other" ? "event" : tone} · ${segments.join(" › ")}`, tone };
}
