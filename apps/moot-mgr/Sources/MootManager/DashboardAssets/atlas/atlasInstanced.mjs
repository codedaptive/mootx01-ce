import * as THREE from "three";

// An instanced geometry over base with the given instance attributes. It owns
// copies of base's attributes: disposing one layer's geometry deletes its GPU
// buffers, which must not be buffers another layer still draws with.
export function atlasInstanced(base, attrs) {
  const g = new THREE.InstancedBufferGeometry();
  g.setIndex(base.index.clone());
  for (const name of Object.keys(base.attributes)) g.setAttribute(name, base.attributes[name].clone());
  for (const name of Object.keys(attrs)) g.setAttribute(name, attrs[name]);
  g.instanceCount = 0;
  return g;
}
