import { areaConfig } from "./areaConfig.mjs";

// Starts one ripple at (x, y, z) of world radius `radius` in colour rgb, in
// the next slot of the pool (areaLivePools), born now on the shared clock.
export function areaRipple(s, x, y, z, radius, rgb) {
  if (!s.ripples) return;
  const g = s.ripples.geometry, i = s.rippleNext++ % areaConfig.ripples;
  g.getAttribute("position").setXYZ(i, x, y, z);
  g.getAttribute("aBorn").setX(i, s.u.uTime.value);
  g.getAttribute("aRadius").setX(i, radius);
  g.getAttribute("aColor").setXYZ(i, rgb[0], rgb[1], rgb[2]);
  for (const name of ["position", "aBorn", "aRadius", "aColor"]) g.getAttribute(name).needsUpdate = true;
}
