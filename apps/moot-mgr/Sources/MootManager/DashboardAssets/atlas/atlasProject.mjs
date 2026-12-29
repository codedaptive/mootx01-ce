// World point (x, y, z) → out = [stage x px, stage y px, 1 when inside the
// depth range else 0].
export function atlasProject(a, x, y, z, out) {
  const v = a.tmp.set(x, y, z).project(a.camera);
  out[0] = (v.x + 1) / 2 * a.width;
  out[1] = (1 - v.y) / 2 * a.height;
  out[2] = v.z < 1 && v.z > -1 ? 1 : 0;
  return out;
}
