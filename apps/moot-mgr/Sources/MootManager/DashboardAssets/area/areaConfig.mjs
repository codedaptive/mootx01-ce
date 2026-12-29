// The area map's fixed budgets and proportions.
export const areaConfig = Object.freeze({
  wingFetches: 3,          // level=wing requests in flight while rooms stream in
  roomFetches: 2,          // level=room requests in flight
  // At most 6 rooms open, 12,000 drawers between them (the room level returns at
  // most 2,000 each). A room opens at 70 css px radius on screen, and only once
  // its drawers would sit 7 px apart, so a 2,000-drawer room waits until its
  // radius is about 175 px instead of opening as an unreadable blur.
  roomBudget: Object.freeze({ maxRooms: 6, maxDrawers: 12000, minScreenPx: 70, minSpacingPx: 7 }),
  layerKeep: 8,            // open rooms kept in memory, off screen included
  drawerCap: 16000,        // drawers kept in memory across all open rooms
  estateGap: 0.35,         // gap between estates, as a share of the largest estate radius
  lift: 0.06,              // room float height at recency 1, as a share of its estate's radius
  labelMax: 40,            // label elements in the pool
  ripples: 64,             // ripple slots, reused round-robin
  arcSegs: 16,             // segments per wing-bridge arc
  rippleS: 1.8,            // seconds a ripple lasts
  // Share of a circle's area that front-chain packing of mixed sizes fills. A
  // wing is drawn at radius sqrt(drawers / packDensity) before its rooms are
  // known, and the rooms are scaled into that radius once they arrive, so the
  // estate never reflows while rooms stream in.
  packDensity: 0.62,
  roomDrawerCap: 2000,     // drawers the room level returns at most
});
