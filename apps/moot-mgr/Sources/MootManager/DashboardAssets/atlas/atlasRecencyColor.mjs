import { atlasHex } from "./atlasHex.mjs";

// Cold slate through teal to hot amber: the dark low end keeps old blocks quiet
// on the night canvas, and the warm top marks the hours-old activity.
const STOPS = [[0, "#1b2440"], [0.35, "#24506e"], [0.6, "#2f8f83"], [0.8, "#e0a03a"], [1, "#ffe2b0"]]
  .map(([t, hex]) => [t, atlasHex(hex)]);

// The ramp colour [r, g, b] (0 to 1) of a recency t, clamped to [0, 1] and
// interpolated linearly between the stops.
export function atlasRecencyColor(t) {
  const u = t >= 1 ? 1 : t > 0 ? t : 0;
  const upper = STOPS.findIndex(([stop]) => stop >= u);
  if (upper === 0) return STOPS[0][1].slice();
  const [t0, c0] = STOPS[upper - 1];
  const [t1, c1] = STOPS[upper];
  const f = (u - t0) / (t1 - t0);
  return c0.map((c, i) => c + (c1[i] - c) * f);
}
