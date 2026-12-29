import { atlasInset } from "./atlasInset.mjs";
import { atlasSquarify } from "./atlasSquarify.mjs";
import { atlasWeight } from "./atlasWeight.mjs";

// Wings in an estate rect, or rooms in a wing plot: Map key → { x, z, w, d }.
// opts: { mode, pad, gutter }. The parent pad is capped at 4% of the parent's
// short side and each tile's gutter at 12% of its own, so small plots and
// blocks keep most of their area while large ones get a fixed street width.
export function atlasLayoutChildren(children, parentRect, opts) {
  const inner = atlasInset(parentRect, opts.pad, 0.04);
  const tiles = atlasSquarify(
    children.map((child) => ({ key: child.key, weight: atlasWeight(child.drawerCount, opts.mode) })),
    inner,
  );
  return new Map(children.map((child, i) => [child.key, atlasInset(tiles[i], opts.gutter, 0.12)]));
}
