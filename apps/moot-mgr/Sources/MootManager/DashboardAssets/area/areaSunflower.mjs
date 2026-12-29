const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5));

// Point i of n spread evenly over a disc of the given radius (Vogel's
// sunflower). Index 0 sits nearest the centre, so a caller that sorts by
// recency puts the newest drawer nearest the middle of its region.
export function areaSunflower(i, n, radius) {
  const rho = radius * Math.sqrt((i + 0.5) / Math.max(1, n));
  const theta = i * GOLDEN_ANGLE;
  return { x: rho * Math.cos(theta), y: rho * Math.sin(theta) };
}
