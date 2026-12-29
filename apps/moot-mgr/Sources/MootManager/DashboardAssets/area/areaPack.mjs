// Places c tangent to a and b (on the side that keeps the front chain turning
// one way).
function place(b, a, c) {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const d2 = dx * dx + dy * dy;
  if (!d2) {
    c.x = a.x + c.r;
    c.y = a.y;
    return;
  }
  const a2 = (a.r + c.r) ** 2;
  const b2 = (b.r + c.r) ** 2;
  if (a2 > b2) {
    const x = (d2 + b2 - a2) / (2 * d2);
    const y = Math.sqrt(Math.max(0, b2 / d2 - x * x));
    c.x = b.x - x * dx - y * dy;
    c.y = b.y - x * dy + y * dx;
  } else {
    const x = (d2 + a2 - b2) / (2 * d2);
    const y = Math.sqrt(Math.max(0, a2 / d2 - x * x));
    c.x = a.x + x * dx - y * dy;
    c.y = a.y + x * dy + y * dx;
  }
}

// True when a and b overlap by more than rounding.
function intersects(a, b) {
  const dr = a.r + b.r - 1e-6;
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  return dr > 0 && dr * dr > dx * dx + dy * dy;
}

// Squared distance from the origin of the weighted midpoint of a chain link:
// the link nearest the centre is where the next circle goes.
function score(node) {
  const a = node.c;
  const b = node.next.c;
  const ab = a.r + b.r;
  const dx = (a.x * b.r + b.x * a.r) / ab;
  const dy = (a.y * b.r + b.y * a.r) / ab;
  return dx * dx + dy * dy;
}

// Adds circles[3..] to the front chain that starts with the first three.
function chain(circles) {
  const [a, b] = circles;
  let c = circles[2];
  place(b, a, c);
  let na = { c: a, next: null, prev: null };
  let nb = { c: b, next: null, prev: null };
  let nc = { c, next: null, prev: null };
  na.next = nc.prev = nb;
  nb.next = na.prev = nc;
  nc.next = nb.prev = na;
  pack: for (let i = 3; i < circles.length; ++i) {
    c = circles[i];
    place(na.c, nb.c, c);
    nc = { c, next: null, prev: null };
    // Walk the chain both ways from the link; on an overlap, cut the chain at
    // the circle hit and place c again.
    let j = nb.next;
    let k = na.prev;
    let sj = nb.c.r;
    let sk = na.c.r;
    do {
      if (sj <= sk) {
        if (intersects(j.c, c)) {
          nb = j; na.next = nb; nb.prev = na; --i;
          continue pack;
        }
        sj += j.c.r; j = j.next;
      } else {
        if (intersects(k.c, c)) {
          na = k; na.next = nb; nb.prev = na; --i;
          continue pack;
        }
        sk += k.c.r; k = k.prev;
      }
    } while (j !== k.next);
    nc.prev = na; nc.next = nb; na.next = nb.prev = nb = nc;
    let best = score(na);
    let node = nc;
    while ((node = node.next) !== nb) {
      const s = score(node);
      if (s < best) { na = node; best = s; }
    }
    nb = na.next;
  }
}

// Front-chain circle packing (Wang et al. 2006, the algorithm d3-hierarchy's
// packSiblings uses). Sets x and y on each {r} in place, in the order given
// (sort descending first for a dense core and a halo of small circles),
// centres the result on the origin, and returns the radius of a circle
// enclosing all of them; 0 for none. The enclosing circle is centred on the
// bounding box, not the minimal one: a few percent larger, with no Welzl pass.
export function areaPack(circles) {
  const n = circles.length;
  if (!n) return 0;
  const [a, b] = circles;
  a.x = 0; a.y = 0;
  if (n > 1) { a.x = -b.r; b.x = a.r; b.y = 0; }
  if (n > 2) chain(circles);
  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const c of circles) {
    minX = Math.min(minX, c.x - c.r); minY = Math.min(minY, c.y - c.r);
    maxX = Math.max(maxX, c.x + c.r); maxY = Math.max(maxY, c.y + c.r);
  }
  const cx = (minX + maxX) / 2;
  const cy = (minY + maxY) / 2;
  let radius = 0;
  for (const c of circles) {
    c.x -= cx; c.y -= cy;
    radius = Math.max(radius, Math.hypot(c.x, c.y) + c.r);
  }
  return radius;
}
