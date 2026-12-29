// The order wings' rooms are fetched in: round-robin across the estates
// (areaLayoutEstate models), largest drawerCount first within each (ties by
// id), so a small estate shown beside the primary fills in at the same time.
export function areaWingOrder(estates) {
  const lists = estates.map((e) => e.wings.slice()
    .sort((a, b) => (b.drawerCount - a.drawerCount) || (a.id < b.id ? -1 : a.id > b.id ? 1 : 0)));
  const order = [];
  const longest = Math.max(0, ...lists.map((l) => l.length));
  for (let i = 0; i < longest; i++) for (const l of lists) if (i < l.length) order.push(l[i]);
  return order;
}
