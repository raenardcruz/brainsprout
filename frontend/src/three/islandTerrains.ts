import * as THREE from "three";
import type { BiomeType } from "../types";
import {
  createContactShadowDisc,
  loadPropAsset,
  loadTerrainAsset,
} from "./modelLibrary";
import { BIOME_PALETTES, disposeTerrainCustomResources } from "./sceneUtils";
import {
  createIslandBeachShelf,
  enhanceTerrainWaterAndBeaches,
} from "./waterShaders";

export const MINI_ISLAND_SCALE = 0.38;
export const MINI_ISLAND_Y_OFFSET = -0.02;

interface MountOpts {
  scale?: number;
  rotY?: number;
  shadowRadius?: number;
  shadowOpacity?: number;
  userData?: Record<string, unknown>;
  onLoaded?: (obj: THREE.Group) => void;
}

function mountClayAsset(
  group: THREE.Group,
  loaderPromise: Promise<THREE.Group>,
  pos: [number, number, number],
  opts: MountOpts = {},
): void {
  if (opts.shadowRadius && opts.shadowRadius > 0) {
    const disc = createContactShadowDisc(opts.shadowRadius, opts.shadowOpacity ?? 0.46);
    disc.position.set(pos[0], pos[1] + 0.015, pos[2]);
    group.add(disc);
  }

  void loaderPromise
    .then((obj) => {
      if (!group.parent) return;
      obj.position.set(pos[0], pos[1], pos[2]);
      if (opts.scale !== undefined) obj.scale.setScalar(opts.scale);
      if (opts.rotY !== undefined) obj.rotation.y = opts.rotY;
      if (opts.userData) {
        Object.assign(obj.userData, opts.userData);
      }
      opts.onLoaded?.(obj);
      group.add(obj);
    })
    .catch((err) => {
      console.warn("Failed to load terrain prop asset", err);
    });
}

function populateMeadowLandmarks(group: THREE.Group): void {
  // Subtle lily pads floating in the SW pond (-3.8, 2.6)
  for (const [lx, lz, rot] of [
    [-4.1, 2.4, 0.4],
    [-3.5, 2.8, 2.1],
  ] as [number, number, number][]) {
    mountClayAsset(group, loadPropAsset("lily_pad"), [lx, 0.34, lz], {
      scale: 0.9,
      rotY: rot,
    });
  }
}

function populateAutumnLandmarks(group: THREE.Group): void {
  // Coastal harbor pier + docked sailboat attached to east-southeast stone harbor quay (7.44, 3.14)
  mountClayAsset(group, loadPropAsset("wooden_pier"), [9.58, 0.22, 4.10], {
    rotY: 1.15,
  });
  mountClayAsset(group, loadPropAsset("sailboat"), [10.51, -0.25, 2.87], {
    scale: 1.55,
    rotY: 1.05,
    userData: { isDockedBoat: true },
  });
}

function populateAlpineLandmarks(group: THREE.Group): void {
  // Towering snow-capped sculpted peaks along northern horizon
  for (const [mx, mz, s, rot] of [
    [-3.1, -5.6, 1.05, 0.3],
    [0.15, -5.95, 1.25, -0.2],
    [3.2, -5.45, 0.98, 1.1],
  ] as [number, number, number, number][]) {
    mountClayAsset(group, loadPropAsset("alpine_peak"), [mx, 0.12, mz], {
      scale: s,
      rotY: rot,
    });
  }

  // Timber arched footbridge over frozen alpine stream
  mountClayAsset(group, loadPropAsset("wooden_bridge"), [0.0, 0.31, 2.05], {
    scale: 1.1,
    rotY: Math.PI / 2,
    shadowRadius: 0.65,
    shadowOpacity: 0.3,
  });

  // Floating ice floes bobbing in fjord water outside larger shoreline
  for (const [fx, fy, fz, rot] of [
    [-8.1, -0.34, 3.3, 0.2],
    [8.0, -0.34, 2.9, 1.1],
    [2.5, -0.34, 7.8, 2.2],
    [-3.9, -0.34, 7.4, 3.0],
  ] as [number, number, number, number][]) {
    mountClayAsset(group, loadPropAsset("ice_floe"), [fx, fy, fz], {
      scale: 1.05,
      rotY: rot,
      userData: { isIceFloe: true, floePhase: rot * 1.3, baseY: fy },
    });
  }
}

function attachBeachShelf(
  group: THREE.Group,
  biome: BiomeType,
  opts: { waterLevel: number; scale: number; yOffset: number; maxOuterFactor: number },
): void {
  const shelf = createIslandBeachShelf(biome, opts);
  group.add(shelf.mesh);
  if (!Array.isArray(group.userData.shaderUniforms)) {
    group.userData.shaderUniforms = [];
  }
  (group.userData.shaderUniforms as { uTime: { value: number } }[]).push(shelf.uniforms);
}

function createProceduralTerrainPlaceholder(
  biome: BiomeType,
  scale: number,
  yOffset: number,
): THREE.Group {
  const palette = BIOME_PALETTES[biome];
  const placeholder = new THREE.Group();
  placeholder.position.set(0, yOffset, 0);
  placeholder.scale.setScalar(scale);

  const sandGeo = new THREE.CylinderGeometry(6.9, 7.6, 0.56, 28);
  const sandMat = new THREE.MeshStandardMaterial({
    color: palette.sand,
    roughness: 0.9,
  });
  sandGeo.userData.disposeCustomResource = true;
  sandMat.userData.disposeCustomResource = true;
  const sandMesh = new THREE.Mesh(sandGeo, sandMat);
  sandMesh.position.y = -0.02;
  sandMesh.receiveShadow = true;
  placeholder.add(sandMesh);

  const grassGeo = new THREE.CylinderGeometry(5.55, 6.2, 0.42, 28);
  const grassMat = new THREE.MeshStandardMaterial({
    color: palette.grass,
    roughness: 0.85,
  });
  grassGeo.userData.disposeCustomResource = true;
  grassMat.userData.disposeCustomResource = true;
  const grassMesh = new THREE.Mesh(grassGeo, grassMat);
  grassMesh.position.y = 0.14;
  grassMesh.receiveShadow = true;
  grassMesh.castShadow = true;
  placeholder.add(grassMesh);

  return placeholder;
}

/** Full-scale smooth clay island terrain builder for IslandScene.vue */
export function buildIslandTerrain(biome: BiomeType, waterLevel = -0.36): THREE.Group {
  const group = new THREE.Group();
  const terrainSurfaceMeshes: THREE.Object3D[] = [];
  group.userData.terrainSurfaceMeshes = terrainSurfaceMeshes;

  attachBeachShelf(group, biome, {
    waterLevel,
    scale: 1.0,
    yOffset: 0,
    maxOuterFactor: 1.65,
  });

  const placeholder = createProceduralTerrainPlaceholder(biome, 1.0, 0);
  group.add(placeholder);

  mountClayAsset(group, loadTerrainAsset(biome, 0), [0, 0, 0], {
    onLoaded: (obj) => {
      if (placeholder.parent) {
        group.remove(placeholder);
        disposeTerrainCustomResources(placeholder);
      }
      enhanceTerrainWaterAndBeaches(obj, biome, waterLevel, group, false);
      terrainSurfaceMeshes.push(obj);
    },
  });

  switch (biome) {
    case "meadow":
      populateMeadowLandmarks(group);
      break;
    case "autumn":
      populateAutumnLandmarks(group);
      break;
    case "alpine":
      populateAlpineLandmarks(group);
      break;
    case "tropical":
      break;
  }

  return group;
}

/** World-map scale smooth clay terrain builder for ArchipelagoScene.vue */
export function buildMiniIslandTerrain(biome: BiomeType, waterLevel = -0.26): THREE.Group {
  const group = new THREE.Group();

  attachBeachShelf(group, biome, {
    waterLevel,
    scale: MINI_ISLAND_SCALE,
    yOffset: 0,
    maxOuterFactor: 1.44,
  });

  const placeholder = createProceduralTerrainPlaceholder(
    biome,
    MINI_ISLAND_SCALE,
    MINI_ISLAND_Y_OFFSET,
  );
  group.add(placeholder);

  mountClayAsset(group, loadTerrainAsset(biome, 0), [0, MINI_ISLAND_Y_OFFSET, 0], {
    scale: MINI_ISLAND_SCALE,
    onLoaded: (obj) => {
      if (placeholder.parent) {
        group.remove(placeholder);
        disposeTerrainCustomResources(placeholder);
      }
      enhanceTerrainWaterAndBeaches(obj, biome, waterLevel, group, true);
    },
  });

  if (biome === "alpine") {
    for (const [px, pz, s] of [
      [-3.1 * MINI_ISLAND_SCALE, -5.6 * MINI_ISLAND_SCALE, 1.05 * MINI_ISLAND_SCALE],
      [0.15 * MINI_ISLAND_SCALE, -5.95 * MINI_ISLAND_SCALE, 1.25 * MINI_ISLAND_SCALE],
      [3.2 * MINI_ISLAND_SCALE, -5.45 * MINI_ISLAND_SCALE, 0.98 * MINI_ISLAND_SCALE],
    ] as [number, number, number][]) {
      mountClayAsset(group, loadPropAsset("alpine_peak"), [px, 0.04, pz], { scale: s });
    }
    mountClayAsset(
      group,
      loadPropAsset("ice_floe"),
      [-8.0 * MINI_ISLAND_SCALE, -0.23, 3.2 * MINI_ISLAND_SCALE],
      {
        scale: 1.0 * MINI_ISLAND_SCALE,
        userData: { isIceFloe: true, floePhase: 0.5, baseY: -0.23 },
      },
    );
  } else if (biome === "autumn") {
    mountClayAsset(
      group,
      loadPropAsset("wooden_pier"),
      [9.58 * MINI_ISLAND_SCALE, 0.22 * MINI_ISLAND_SCALE + MINI_ISLAND_Y_OFFSET, 4.10 * MINI_ISLAND_SCALE],
      {
        scale: MINI_ISLAND_SCALE,
        rotY: 1.15,
      },
    );
    mountClayAsset(
      group,
      loadPropAsset("sailboat"),
      [10.51 * MINI_ISLAND_SCALE, -0.21, 2.87 * MINI_ISLAND_SCALE],
      {
        scale: 1.55 * MINI_ISLAND_SCALE,
        rotY: 1.05,
        userData: { isDockedBoat: true },
      },
    );
  }

  return group;
}
