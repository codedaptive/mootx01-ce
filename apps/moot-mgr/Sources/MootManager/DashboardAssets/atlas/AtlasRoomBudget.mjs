// LRU budget for open rooms: new AtlasRoomBudget({ maxRooms, maxDrawers }).
// Map insertion order is use order, oldest first.
export class AtlasRoomBudget {
  constructor(limits) {
    this.maxRooms = limits.maxRooms;
    this.maxDrawers = limits.maxDrawers;
    this.rooms = new Map();
    this.total = 0;
  }

  get keys() { return [...this.rooms.keys()]; }

  get drawers() { return this.total; }

  has(key) { return this.rooms.has(key); }

  close(key) {
    if (!this.rooms.has(key)) return;
    this.total -= this.rooms.get(key);
    this.rooms.delete(key);
  }

  touch(key) {
    if (!this.rooms.has(key)) return;
    const count = this.rooms.get(key);
    this.rooms.delete(key);
    this.rooms.set(key, count);
  }

  // Marks key most recently used and returns the keys evicted, oldest first,
  // until both limits hold. The key just opened and the pinned keys are never
  // evicted, so they alone may keep the budget over its limits.
  open(key, drawerCount, pinned = []) {
    this.close(key);
    this.rooms.set(key, drawerCount);
    this.total += drawerCount;
    const keep = new Set(pinned).add(key);
    const evicted = [];
    for (const candidate of this.keys) {
      if (this.rooms.size <= this.maxRooms && this.total <= this.maxDrawers) break;
      if (keep.has(candidate)) continue;
      this.close(candidate);
      evicted.push(candidate);
    }
    return evicted;
  }
}
