// The atlas's fixed sizes, times and budgets. World units: the largest island
// is 100 a side (atlasLayoutEstates).
const deg = (d) => d * Math.PI / 180;

export const atlasConfig = Object.freeze({
  // The canvas is a night scene in both themes; fog fades distance into the same colour.
  bg: 0x06070e,
  bgRgb: [6 / 255, 7 / 255, 14 / 255],
  // The wing gutter is the street between districts at the whole-estate view;
  // the room gutter keeps blocks apart once a district fills the screen.
  wingLayout: { pad: 1.6, gutter: 0.55 },
  roomLayout: { pad: 0.3, gutter: 0.07 },
  plotH: 0.06,      // a loaded wing's plot, under its room blocks
  floorH: 0.04,     // an open room's floor plate
  easeS: 0.3,       // plot down / blocks up when a wing's rooms arrive
  riseS: 0.5,       // districts rising on the first frame, staggered by size
  flyMs: 750,
  inflight: 4,      // level=wing requests in flight at once
  roomCap: 80000,   // room instances drawn before further wings stay whole
  bridgeCap: 6000,  // bridge arcs, highest edgeCount first
  polar: deg(50),
  wingPolar: deg(32),  // steeper over a district so its towers hide fewer of its blocks
  // Steep views over an open room's shelf, most preferred first: arcs loop over the shelf, not wall it off.
  shelfPolars: [deg(24), deg(16), deg(10)],
  shelfH: 0.3,       // the box framed over a shelf: its glyphs and the low part of its arcs
  shelfCellPx: 22,   // the smallest shelf cell a flight frames: a glyph's shape still reads
  topPolar: deg(6),  // just above OrbitControls' 5° floor
  fov: 40,
  labelIntervalMs: 100,
  autoOpen: { restMs: 250, minPx: 320 },
  rings: 48,
  ringS: 1.6,
  dragPx: 5,
  roomBudget: { maxRooms: 8, maxDrawers: 16000 },
  // Arc kind and lifecycle values outside the atlasEncoding rows: bridges are not filtered by the legend chips.
  noKind: 10,
  noLife: 5,
});
