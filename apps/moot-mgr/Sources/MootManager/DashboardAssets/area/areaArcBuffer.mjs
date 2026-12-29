// The vertex arrays of one line-segments mesh, room for segCapacity segments
// (two vertices each): pos xyz, col rgba, dash (distance along the arc in dash
// periods), style (the line shader's), ends (two drawer indices, or a live
// arc's birth time). n is the vertices written so far (areaArc appends).
export function areaArcBuffer(segCapacity) {
  const v = segCapacity * 2;
  return {
    n: 0, pos: new Float32Array(v * 3), col: new Float32Array(v * 4), dash: new Float32Array(v),
    style: new Float32Array(v), ends: new Float32Array(v * 2),
  };
}
