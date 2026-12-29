// Writes disc i of an areaDiscMesh: centre, radius, colour, withheld (drawn
// hatched grey) and emphasis, and marks the attributes for upload.
export function areaDiscSet(mesh, i, x, y, z, r, rgb, withheld, emph) {
  const g = mesh.geometry;
  g.getAttribute("iCenter").setXYZ(i, x, y, z);
  g.getAttribute("iRadius").setX(i, r);
  g.getAttribute("iColor").setXYZ(i, rgb[0], rgb[1], rgb[2]);
  g.getAttribute("iStyle").setXY(i, withheld ? 1 : 0, emph);
  for (const name of ["iCenter", "iRadius", "iColor", "iStyle"]) g.getAttribute(name).needsUpdate = true;
}
