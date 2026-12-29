// Block height for a link count, on an absolute log scale so heights compare
// across wings and estates. The 0.12 base keeps a block with no links a
// visible slab; each decade of links adds 2 world units.
export function atlasLinkHeight(links) {
  return 0.12 + 2.0 * Math.log10(1 + Math.max(0, links));
}
