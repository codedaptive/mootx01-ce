// Treemap weight of a drawer count. "true" makes area proportional to drawers;
// "balanced" uses the square root so a 20,000-drawer room does not reduce
// single-drawer rooms to slivers. An empty item still weighs 1.
export function atlasWeight(count, mode) {
  const floor = count > 1 ? count : 1;
  return mode === "balanced" ? Math.sqrt(floor) : floor;
}
