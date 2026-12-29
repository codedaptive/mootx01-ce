import { atlasTier } from "./atlasTier.mjs";
import { atlasWithheld } from "./atlasWithheld.mjs";

const WITHHELD_WORD = Object.freeze({ restricted: "Restricted", secret: "Secret" });

// The path an atlas item's name takes (R-354). kind is "estate", "wing",
// "room" or "drawer". A wing or room carries `hidden` (true when GLK withholds
// its name) and no tier; a drawer carries its sensitivity tier. An item is
// withheld when it is hidden, or when its tier is not normal or elevated, or,
// with no tier, unless it is `hidden: false` (fail closed). A withheld item
// reads "Restricted <kind>", "Secret <kind>" or "Withheld <kind>", and a label
// served on it is ignored. The id is never read, so no name is built from one.
// Estates are never withheld. Drawers have no names: a permitted drawer reads
// "Drawer".
export function atlasDisplayName(item, kind) {
  const isEstate = kind === "estate";
  const tier = isEstate ? "normal" : atlasTier(item.sensitivity);
  const withheld = !isEstate && (item.hidden === true ||
    (item.sensitivity != null ? atlasWithheld(item.sensitivity) : item.hidden !== false));
  if (withheld) return { name: null, text: `${WITHHELD_WORD[tier] ?? "Withheld"} ${kind}`, withheld, tier };
  const label = kind !== "drawer" && typeof item.label === "string" ? item.label.trim() : "";
  const name = label || null;
  const text = name ?? (kind === "drawer" ? "Drawer" : `Unlabelled ${kind}`);
  return { name, text, withheld, tier };
}
