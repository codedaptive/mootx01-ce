// Squarified treemap (Bruls, Huizing, van Wijk). items: [{ key, weight }] with
// weight > 0; rect: { x, z, w, d }. Tiles come back aligned to the input order,
// each with area rect.w * rect.d * weight / total. Items are laid out by weight
// descending, ties by key ascending, so the result does not depend on input
// order. Iterative, so 20,000 items need no recursion.
export function atlasSquarify(items, rect) {
  const tiles = new Array(items.length);
  const total = items.reduce((sum, item) => sum + item.weight, 0);
  const order = items.map((_, i) => i).sort((a, b) =>
    items[b].weight - items[a].weight || compareKeys(items[a].key, items[b].key));
  const scale = (rect.w * rect.d) / total;
  const free = { x: rect.x, z: rect.z, w: rect.w, d: rect.d };
  for (let start = 0; start < order.length;) {
    const end = rowEnd(order, items, start, scale, Math.min(free.w, free.d));
    layRow(order, items, start, end, scale, free, tiles);
    start = end;
  }
  return tiles;
}

function compareKeys(a, b) {
  if (a < b) return -1;
  return a > b ? 1 : 0;
}

// A row grows while the next item does not worsen its worst aspect ratio; a
// tie grows the row.
function rowEnd(order, items, start, scale, side) {
  const side2 = side * side;
  let sum = 0, max = 0, worst = Infinity, end = start;
  while (end < order.length) {
    const area = items[order[end]].weight * scale;
    const nextSum = sum + area;
    const nextMax = Math.max(max, area);
    // Items arrive weight-descending, so the newest item is the row's smallest.
    const nextWorst = Math.max(side2 * nextMax / (nextSum * nextSum), (nextSum * nextSum) / (side2 * area));
    if (nextWorst > worst) break;
    sum = nextSum; max = nextMax; worst = nextWorst; end++;
  }
  return end;
}

// Lays one row along the shorter side of the free rect at its min corner, then
// moves the free rect past it: when w >= d the row is a column at min x with
// tiles by increasing z, otherwise a strip at min z with tiles by increasing x.
// The last tile of a row and the last row take the exact remainder, so float
// error leaves no sliver and never overruns the rect.
function layRow(order, items, start, end, scale, free, tiles) {
  let weight = 0;
  for (let k = start; k < end; k++) weight += items[order[k]].weight;
  const column = free.w >= free.d;
  const side = column ? free.d : free.w;
  const remainder = column ? free.w : free.d;
  const thickness = end === order.length ? remainder : (weight * scale) / side;
  let offset = 0;
  for (let k = start; k < end; k++) {
    const length = k === end - 1 ? side - offset : (side * items[order[k]].weight) / weight;
    tiles[order[k]] = column
      ? { x: free.x, z: free.z + offset, w: thickness, d: length }
      : { x: free.x + offset, z: free.z, w: length, d: thickness };
    offset += length;
  }
  if (column) {
    free.x += thickness;
    free.w = Math.max(0, free.w - thickness);
  } else {
    free.z += thickness;
    free.d = Math.max(0, free.d - thickness);
  }
}
