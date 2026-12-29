import * as THREE from "three";
import { AtlasArcLayer } from "./AtlasArcLayer.mjs";
import { AtlasBlockLayer } from "./AtlasBlockLayer.mjs";
import { AtlasRings } from "./AtlasRings.mjs";
import { atlasArcShader } from "./atlasArcShader.mjs";
import { atlasBlockShader } from "./atlasBlockShader.mjs";
import { atlasConfig } from "./atlasConfig.mjs";
import { atlasEncoding } from "./atlasEncoding.mjs";
import { atlasGlowShader } from "./atlasGlowShader.mjs";
import { atlasGroundShader } from "./atlasGroundShader.mjs";
import { atlasPlateShader } from "./atlasPlateShader.mjs";
import { atlasPointsShader } from "./atlasPointsShader.mjs";
import { atlasRingShader } from "./atlasRingShader.mjs";
import { atlasUnitStrip } from "./atlasUnitStrip.mjs";

function shader(program, uniforms, extra) {
  return new THREE.ShaderMaterial({ vertexShader: program.vertex, fragmentShader: program.fragment, uniforms, ...extra });
}

// The run's materials, unit geometries, ground, block and arc layers and ring
// pool, all added to a.scene; a.u holds the shared uniforms.
export function atlasScene(a) {
  const u = a.u;
  const additive = { transparent: true, depthWrite: false, blending: THREE.CustomBlending,
    blendSrc: THREE.OneFactor, blendDst: THREE.OneFactor, blendEquation: THREE.AddEquation };
  a.mat = {
    block: shader(atlasBlockShader, { uTime: u.uTime, uFogColor: u.uFogColor, uFog: u.uFog,
      uElevated: u.uElevated, uRestricted: u.uRestricted, uSecret: u.uSecret }),
    glow: shader(atlasGlowShader, {}, { ...additive, blendEquation: THREE.MaxEquation }),
    ground: shader(atlasGroundShader, { uFogColor: u.uFogColor, uFog: u.uFog,
      uRect: { value: new THREE.Vector4(0, 0, 1, 1) }, uIsland: { value: 0 } }),
    arc: shader(atlasArcShader, { uTime: u.uTime, uViewport: u.uViewport, uPixelRatio: u.uPixelRatio,
      uKindMask: u.uKindMask, uLifeMask: u.uLifeMask, uContestedOnly: u.uContestedOnly, uContested: u.uContested },
    { side: THREE.DoubleSide, ...additive }),
    points: shader(atlasPointsShader, { uScale: u.uScale, uPixelRatio: u.uPixelRatio, uRing: u.uRing,
      uContested: u.uContested, uRestricted: u.uRestricted, uSecret: u.uSecret }, { transparent: true, depthWrite: false }),
    plate: shader(atlasPlateShader, { uRestricted: u.uRestricted }, { side: THREE.DoubleSide }),
    ring: shader(atlasRingShader, { uTime: u.uTime, uRingLife: u.uRingLife }, additive),
    kg: new THREE.LineBasicMaterial({ color: atlasEncoding.edgeType.kgFact, transparent: true, opacity: 0.18,
      depthWrite: false, blending: THREE.AdditiveBlending }),
    lattice: new THREE.LineBasicMaterial({ color: atlasEncoding.edgeType.nmf_bond, transparent: true, opacity: 0.1,
      depthWrite: false, blending: THREE.AdditiveBlending }),
  };
  a.unitBox = new THREE.BoxGeometry(1, 1, 1).translate(0, 0.5, 0);
  a.unitQuad = new THREE.PlaneGeometry(1, 1).rotateX(-Math.PI / 2);
  a.unitStrip = atlasUnitStrip(16);
  const ground = new THREE.Mesh(new THREE.PlaneGeometry(6000, 6000).rotateX(-Math.PI / 2), a.mat.ground);
  ground.position.y = -0.5;
  ground.renderOrder = 0;
  a.scene.add(ground);
  a.wingLayer = new AtlasBlockLayer(a, 256, 2);
  a.roomLayer = new AtlasBlockLayer(a, 4096, 2);
  a.bridgeArcs = new AtlasArcLayer(a, 512, 8);
  a.rings = new AtlasRings(a, atlasConfig.rings, atlasConfig.ringS);
  // One empty object per per-room material, so compileAsync compiles their programs before any room opens.
  const warm = new THREE.BufferGeometry();
  warm.setAttribute("position", new THREE.Float32BufferAttribute([], 3));
  for (const o of [new THREE.Points(warm, a.mat.points), new THREE.Mesh(warm, a.mat.plate),
    new THREE.LineSegments(warm, a.mat.kg), new THREE.LineSegments(warm, a.mat.lattice)]) {
    o.frustumCulled = false;
    a.scene.add(o);
  }
}
