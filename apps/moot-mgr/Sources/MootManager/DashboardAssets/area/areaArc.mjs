function vertex(buf, x, y, z, dash, rgb, alpha, style, ends) {
  const i = buf.n++;
  buf.pos[i * 3] = x; buf.pos[i * 3 + 1] = y; buf.pos[i * 3 + 2] = z;
  buf.col[i * 4] = rgb[0]; buf.col[i * 4 + 1] = rgb[1]; buf.col[i * 4 + 2] = rgb[2]; buf.col[i * 4 + 3] = alpha;
  buf.dash[i] = dash;
  buf.style[i] = style;
  buf.ends[i * 2] = ends[0]; buf.ends[i * 2 + 1] = ends[1];
}

// Appends to buf (areaArcBuffer) a quadratic arc of segs segments from a to b
// ([x, y, z]) whose control point rises lift above the higher end, as
// 2 * segs vertices. Every vertex carries rgb, alpha, style and ends
// ([e0, e1]); dash counts dash periods of dashUnit world units along the arc
// (its chord plus lift), 0 everywhere when dashUnit is 0.
export function areaArc(buf, a, b, lift, segs, rgb, alpha, style, ends, dashUnit) {
  const [ax, ay, az] = a;
  const [bx, by, bz] = b;
  const mx = (ax + bx) / 2, my = Math.max(ay, by) + lift, mz = (az + bz) / 2;
  const k = dashUnit > 0 ? (Math.hypot(bx - ax, by - ay, bz - az) + lift) / dashUnit : 0;
  let px = ax, py = ay, pz = az, pt = 0;
  for (let s = 1; s <= segs; s++) {
    const t = s / segs, it = 1 - t;
    const x = it * it * ax + 2 * it * t * mx + t * t * bx;
    const y = it * it * ay + 2 * it * t * my + t * t * by;
    const z = it * it * az + 2 * it * t * mz + t * t * bz;
    vertex(buf, px, py, pz, pt * k, rgb, alpha, style, ends);
    vertex(buf, x, y, z, t * k, rgb, alpha, style, ends);
    px = x; py = y; pz = z; pt = t;
  }
}
