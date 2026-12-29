// Takes a mesh out of the scene and frees its GPU buffers and program. The
// shared uniforms its material reads are plain values and need no freeing.
export function areaDispose(obj) {
  if (!obj) return;
  obj.removeFromParent();
  obj.geometry.dispose();
  obj.material.dispose();
}
