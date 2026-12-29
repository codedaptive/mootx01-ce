// Point lookup over many rects, entries [{ key, x, z, w, d }]. A uniform
// bucket grid of about sqrt(n) cells per side, so a lookup scans a handful of
// rects instead of all of them. Rects contain their min edges and exclude their
// max edges; the first entry in input order wins.
export class AtlasRectIndex {
  constructor(entries) {
    this.entries = entries;
    this.cells = Math.max(1, Math.ceil(Math.sqrt(entries.length)));
    this.minX = entries.reduce((min, e) => Math.min(min, e.x), entries.length ? Infinity : 0);
    this.minZ = entries.reduce((min, e) => Math.min(min, e.z), entries.length ? Infinity : 0);
    const maxX = entries.reduce((max, e) => Math.max(max, e.x + e.w), this.minX);
    const maxZ = entries.reduce((max, e) => Math.max(max, e.z + e.d), this.minZ);
    // A zero span (no entries, or all of zero width) still needs a finite cell.
    this.cellW = (maxX - this.minX) / this.cells || 1;
    this.cellD = (maxZ - this.minZ) / this.cells || 1;
    this.buckets = Array.from({ length: this.cells * this.cells }, () => []);
    entries.forEach((e, index) => {
      const c0 = this.column(e.x), c1 = this.column(e.x + e.w);
      const r0 = this.row(e.z), r1 = this.row(e.z + e.d);
      for (let r = r0; r <= r1; r++) for (let c = c0; c <= c1; c++) this.buckets[r * this.cells + c].push(index);
    });
  }

  get size() { return this.entries.length; }

  column(x) { return Math.max(0, Math.min(this.cells - 1, Math.floor((x - this.minX) / this.cellW))); }

  row(z) { return Math.max(0, Math.min(this.cells - 1, Math.floor((z - this.minZ) / this.cellD))); }

  at(x, z) {
    for (const index of this.buckets[this.row(z) * this.cells + this.column(x)]) {
      const e = this.entries[index];
      if (x >= e.x && x < e.x + e.w && z >= e.z && z < e.z + e.d) return e;
    }
    return null;
  }
}
