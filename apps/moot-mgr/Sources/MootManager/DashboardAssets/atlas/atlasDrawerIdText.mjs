import { atlasWithheld } from "./atlasWithheld.mjs";

// A drawer's id as the page shows it: the id, or "id withheld".
export function atlasDrawerIdText(id, sensitivity) {
  return atlasWithheld(sensitivity) ? "id withheld" : String(id);
}
