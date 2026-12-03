import * as THREE from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import type { BiomeType } from "../types";
import { downscaleTextureInPlace, initialPixelRatio, QUALITY } from "./quality";
import {
  createStylizedOcean,
  disposeTerrainCustomResources,
  updateTerrainShaders,
  type AnimatedOcean,
  type CreateStylizedOceanOptions,
  type WaterBiomeKey,
} from "./waterShaders";

export {
  disposeTerrainCustomResources,
  updateTerrainShaders,
  type AnimatedOcean,
  type WaterBiomeKey,
};

export interface BiomePalette {
  grass: number;
  grassAccent: number;
  sand: number;
  cliff: number;
  treeFoliage: number[];
  roofPrimary: number;
  roofSecondary: number;
}

export const BIOME_PALETTES: Record<BiomeType, BiomePalette> = {
  meadow: {
    grass: 0x7bc950,
    grassAccent: 0x67b640,
    sand: 0xf4dca4,
    cliff: 0x9b7252,
    treeFoliage: [0x5ab847, 0x6ec953, 0x4ca63d],
    roofPrimary: 0x87a86b,
    roofSecondary: 0xc27b4b,
  },
  autumn: {
    grass: 0xdf9b3b,
    grassAccent: 0xc97b2b,
    sand: 0xeec98f,
    cliff: 0x8a5b3c,
    treeFoliage: [0xd95f2b, 0xe89a2c, 0xf2c144],
    roofPrimary: 0xc45e3e,
    roofSecondary: 0x7e965b,
  },
  tropical: {
    grass: 0x99d168,
    grassAccent: 0x82bd55,
    sand: 0xfae7b5,
    cliff: 0xc99f6b,
    treeFoliage: [0x59b848, 0x6cc955],
    roofPrimary: 0xe8835a,
    roofSecondary: 0xe5a97f,
  },
  alpine: {
    grass: 0xe8f3f8,
    grassAccent: 0xcfe4ef,
    sand: 0x93a8b8,
    cliff: 0x728496,
    treeFoliage: [0x3d7d63, 0x4f9174, 0xf2f9fc],
    roofPrimary: 0x6483a3,
    roofSecondary: 0x8b6e57,
  },
};

export function createRenderer(container: HTMLElement): THREE.WebGLRenderer {
  const renderer = new THREE.WebGLRenderer({
    antialias: QUALITY.antialias,
    powerPreference: "high-performance",
  });
  renderer.setPixelRatio(initialPixelRatio());
  renderer.setSize(container.clientWidth, container.clientHeight);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = QUALITY.shadowType;
  renderer.shadowMap.autoUpdate = QUALITY.shadowUpdateInterval <= 1;
  renderer.shadowMap.needsUpdate = true;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.04;
  container.appendChild(renderer.domElement);
  return renderer;
}

export function addStorybookLighting(
  scene: THREE.Scene,
  renderer?: THREE.WebGLRenderer,
  shadowBounds = 13,
): () => void {
  let disposeEnv: (() => void) | undefined;
  if (renderer) {
    const pmrem = new THREE.PMREMGenerator(renderer);
    const roomEnv = new RoomEnvironment();
    const envRT = pmrem.fromScene(roomEnv, 0.04);
    scene.environment = envRT.texture;
    (scene as THREE.Scene & { environmentIntensity?: number }).environmentIntensity = 0.34;
    roomEnv.dispose();
    disposeEnv = () => {
      if (scene.environment === envRT.texture) {
        scene.environment = null;
      }
      envRT.dispose();
      pmrem.dispose();
    };
  }

  const hemi = new THREE.HemisphereLight(0xe6f6ff, 0x5c7054, 0.61);
  scene.add(hemi);

  const sun = new THREE.DirectionalLight(0xfff0c6, 2.72);
  sun.position.set(16, 17, 13);
  sun.castShadow = true;
  sun.shadow.mapSize.width = QUALITY.shadowMapSize;
  sun.shadow.mapSize.height = QUALITY.shadowMapSize;
  sun.shadow.camera.near = 2;
  sun.shadow.camera.far = 75;
  sun.shadow.camera.left = -shadowBounds;
  sun.shadow.camera.right = shadowBounds;
  sun.shadow.camera.top = shadowBounds;
  sun.shadow.camera.bottom = -shadowBounds;
  sun.shadow.bias = -0.0002;
  sun.shadow.normalBias = 0.022;
  sun.shadow.radius = 2.0;
  scene.add(sun);

  const fill = new THREE.DirectionalLight(0xb8e6ff, 0.24);
  fill.position.set(-14, 10, -12);
  scene.add(fill);

  return () => {
    disposeEnv?.();
  };
}

export function createOcean(
  scene: THREE.Scene,
  size = 180,
  options?: CreateStylizedOceanOptions,
): AnimatedOcean {
  return createStylizedOcean(scene, size, options);
}

export function tagOriginalMaterials(root: THREE.Object3D): void {
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh && obj.material instanceof THREE.MeshStandardMaterial) {
      obj.userData.originalColor = obj.material.color.clone();
      obj.userData.originalEmissive = obj.material.emissive.clone();
      obj.userData.originalEmissiveIntensity = obj.material.emissiveIntensity;
      obj.castShadow = true;
      obj.receiveShadow = true;
    }
  });
}

export function createTree(biome: BiomeType, scale = 1): THREE.Group {
  const palette = BIOME_PALETTES[biome];
  const group = new THREE.Group();

  if (biome === "tropical") {
    const trunkMat = new THREE.MeshStandardMaterial({ color: 0xa6784e, roughness: 0.85 });
    const trunk = new THREE.Mesh(new THREE.CylinderGeometry(0.11, 0.17, 1.35, 7), trunkMat);
    trunk.position.y = 0.65;
    trunk.rotation.z = 0.12;
    trunk.castShadow = true;
    group.add(trunk);

    const leafMat = new THREE.MeshStandardMaterial({
      color: palette.treeFoliage[0],
      roughness: 0.7,
    });
    for (let i = 0; i < 5; i++) {
      const frond = new THREE.Mesh(new THREE.ConeGeometry(0.24, 0.85, 5), leafMat);
      const angle = (i / 5) * Math.PI * 2;
      frond.position.set(Math.cos(angle) * 0.25, 1.3, Math.sin(angle) * 0.25);
      frond.rotation.z = -Math.PI / 2.4;
      frond.rotation.y = -angle;
      frond.castShadow = true;
      group.add(frond);
    }
  } else if (biome === "alpine") {
    const trunk = new THREE.Mesh(
      new THREE.CylinderGeometry(0.1, 0.15, 0.5, 6),
      new THREE.MeshStandardMaterial({ color: 0x6f4e37, roughness: 0.9 }),
    );
    trunk.position.y = 0.25;
    group.add(trunk);

    const pineMat = new THREE.MeshStandardMaterial({ color: 0x3b7b62, roughness: 0.8 });
    const snowMat = new THREE.MeshStandardMaterial({ color: 0xf4fafd, roughness: 0.65 });
    for (let tier = 0; tier < 3; tier++) {
      const cone = new THREE.Mesh(new THREE.ConeGeometry(0.56 - tier * 0.12, 0.68, 7), pineMat);
      cone.position.y = 0.65 + tier * 0.4;
      cone.castShadow = true;
      group.add(cone);

      const cap = new THREE.Mesh(new THREE.ConeGeometry(0.32 - tier * 0.06, 0.26, 7), snowMat);
      cap.position.y = 0.88 + tier * 0.4;
      group.add(cap);
    }
  } else {
    const trunk = new THREE.Mesh(
      new THREE.CylinderGeometry(0.12, 0.17, 0.65, 7),
      new THREE.MeshStandardMaterial({ color: 0x7b5236, roughness: 0.9 }),
    );
    trunk.position.y = 0.32;
    trunk.castShadow = true;
    group.add(trunk);

    const color =
      palette.treeFoliage[Math.floor(Math.random() * palette.treeFoliage.length)] ?? 0x5ab847;
    const canopyMat = new THREE.MeshStandardMaterial({ color, roughness: 0.78 });

    const puffs: [number, number, number, number][] = [
      [0, 0.92, 0, 0.52],
      [-0.28, 0.78, 0.16, 0.36],
      [0.27, 0.82, -0.14, 0.38],
      [0.06, 1.24, 0.06, 0.34],
    ];
    for (const [x, y, z, r] of puffs) {
      const puff = new THREE.Mesh(new THREE.IcosahedronGeometry(r, 1), canopyMat);
      puff.position.set(x, y, z);
      puff.castShadow = true;
      puff.receiveShadow = true;
      group.add(puff);
    }
  }

  group.scale.setScalar(scale);
  return group;
}

export function createBuildingMesh(
  buildingType: string,
  biome: BiomeType,
): THREE.Group {
  const palette = BIOME_PALETTES[biome];
  const group = new THREE.Group();

  const wallMat = new THREE.MeshStandardMaterial({
    color: biome === "tropical" ? 0xf6d8c5 : 0xf2e4c9,
    roughness: 0.78,
  });
  const timberMat = new THREE.MeshStandardMaterial({
    color: 0x7e5437,
    roughness: 0.85,
  });
  const roofColor =
    buildingType === "hut" || buildingType === "lodge"
      ? palette.roofSecondary
      : palette.roofPrimary;
  const roofMat = new THREE.MeshStandardMaterial({
    color: roofColor,
    roughness: 0.72,
  });
  const doorMat = new THREE.MeshStandardMaterial({
    color: 0x3b2618,
    roughness: 0.9,
  });
  const windowMat = new THREE.MeshStandardMaterial({
    color: 0xffe48f,
    emissive: 0xffb703,
    emissiveIntensity: 0.35,
    roughness: 0.4,
  });

  const isTall =
    buildingType === "lighthouse" ||
    buildingType === "citadel" ||
    buildingType === "keep" ||
    buildingType === "summit" ||
    buildingType === "watchtower";

  if (buildingType === "lantern_arch") {
    const stoneBase = new THREE.Mesh(
      new THREE.BoxGeometry(1.4, 0.14, 0.65),
      new THREE.MeshStandardMaterial({ color: 0x99958d, roughness: 0.9 }),
    );
    stoneBase.position.y = 0.07;
    group.add(stoneBase);

    for (const sx of [-0.52, 0.52]) {
      const pillar = new THREE.Mesh(new THREE.BoxGeometry(0.16, 1.32, 0.16), timberMat);
      pillar.position.set(sx, 0.78, 0);
      group.add(pillar);
    }

    const crossBeam = new THREE.Mesh(new THREE.BoxGeometry(1.52, 0.16, 0.24), timberMat);
    crossBeam.position.set(0, 1.44, 0);
    group.add(crossBeam);

    const roofCap = new THREE.Mesh(new THREE.BoxGeometry(1.66, 0.12, 0.42), roofMat);
    roofCap.position.set(0, 1.56, 0);
    group.add(roofCap);

    for (const lx of [-0.26, 0.26]) {
      const cord = new THREE.Mesh(new THREE.CylinderGeometry(0.02, 0.02, 0.22, 6), doorMat);
      cord.position.set(lx, 1.28, 0);
      group.add(cord);
      const lantern = new THREE.Mesh(new THREE.SphereGeometry(0.11, 8, 8), windowMat);
      lantern.position.set(lx, 1.13, 0);
      group.add(lantern);
    }
  } else if (buildingType === "gazebo") {
    const platform = new THREE.Mesh(
      new THREE.CylinderGeometry(0.95, 1.04, 0.18, 8),
      new THREE.MeshStandardMaterial({ color: 0xa59e92, roughness: 0.88 }),
    );
    platform.position.y = 0.09;
    group.add(platform);

    for (let i = 0; i < 6; i++) {
      const a = (i / 6) * Math.PI * 2;
      const col = new THREE.Mesh(new THREE.CylinderGeometry(0.05, 0.06, 0.92, 6), timberMat);
      col.position.set(Math.cos(a) * 0.74, 0.62, Math.sin(a) * 0.74);
      group.add(col);
    }

    const roof = new THREE.Mesh(new THREE.ConeGeometry(1.12, 0.64, 8), roofMat);
    roof.position.y = 1.38;
    group.add(roof);

    const lantern = new THREE.Mesh(new THREE.SphereGeometry(0.12, 8, 8), windowMat);
    lantern.position.y = 0.96;
    group.add(lantern);
  } else if (buildingType === "fountain") {
    const basin = new THREE.Mesh(
      new THREE.CylinderGeometry(0.96, 1.08, 0.28, 16),
      new THREE.MeshStandardMaterial({ color: 0xb0a99d, roughness: 0.88 }),
    );
    basin.position.y = 0.14;
    group.add(basin);

    const water = new THREE.Mesh(
      new THREE.CylinderGeometry(0.82, 0.82, 0.08, 16),
      new THREE.MeshStandardMaterial({
        color: 0x3ec5df,
        roughness: 0.18,
        metalness: 0.12,
      }),
    );
    water.position.y = 0.27;
    group.add(water);

    const spire = new THREE.Mesh(
      new THREE.CylinderGeometry(0.16, 0.26, 0.72, 10),
      new THREE.MeshStandardMaterial({ color: 0x99958d, roughness: 0.85 }),
    );
    spire.position.y = 0.62;
    group.add(spire);

    const bowl = new THREE.Mesh(
      new THREE.CylinderGeometry(0.42, 0.22, 0.14, 12),
      new THREE.MeshStandardMaterial({ color: 0xb0a99d, roughness: 0.85 }),
    );
    bowl.position.y = 0.78;
    group.add(bowl);

    const crest = new THREE.Mesh(
      new THREE.OctahedronGeometry(0.16, 0),
      new THREE.MeshStandardMaterial({
        color: 0x7be8ff,
        emissive: 0x2ba4cf,
        emissiveIntensity: 0.45,
        roughness: 0.2,
      }),
    );
    crest.position.y = 1.1;
    group.add(crest);
  } else if (buildingType === "watchtower") {
    const base = new THREE.Mesh(
      new THREE.BoxGeometry(1.12, 0.36, 1.12),
      new THREE.MeshStandardMaterial({ color: 0x918b82, roughness: 0.92 }),
    );
    base.position.y = 0.18;
    group.add(base);

    const shaft = new THREE.Mesh(new THREE.BoxGeometry(0.86, 1.24, 0.86), wallMat);
    shaft.position.y = 0.98;
    group.add(shaft);

    const deck = new THREE.Mesh(new THREE.BoxGeometry(1.16, 0.16, 1.16), timberMat);
    deck.position.y = 1.66;
    group.add(deck);

    const lantern = new THREE.Mesh(new THREE.BoxGeometry(0.42, 0.3, 0.42), windowMat);
    lantern.position.y = 1.88;
    group.add(lantern);

    const roof = new THREE.Mesh(new THREE.ConeGeometry(0.84, 0.62, 4), roofMat);
    roof.position.y = 2.3;
    roof.rotation.y = Math.PI / 4;
    group.add(roof);
  } else if (buildingType === "lighthouse") {
    const tower = new THREE.Mesh(new THREE.CylinderGeometry(0.42, 0.58, 1.9, 10), wallMat);
    tower.position.y = 0.95;
    group.add(tower);

    const stripe = new THREE.Mesh(
      new THREE.CylinderGeometry(0.47, 0.51, 0.45, 10),
      new THREE.MeshStandardMaterial({ color: 0xd95f43, roughness: 0.7 }),
    );
    stripe.position.y = 0.95;
    group.add(stripe);

    const lantern = new THREE.Mesh(new THREE.CylinderGeometry(0.32, 0.32, 0.35, 8), windowMat);
    lantern.position.y = 2.02;
    group.add(lantern);

    const roof = new THREE.Mesh(new THREE.ConeGeometry(0.46, 0.48, 8), roofMat);
    roof.position.y = 2.4;
    group.add(roof);
  } else {
    const width = buildingType === "workshop" || buildingType === "library" ? 1.45 : 1.2;
    const height = isTall ? 1.25 : 0.88;
    const depth = buildingType === "library" ? 1.35 : 1.15;

    // Stone foundation
    const base = new THREE.Mesh(
      new THREE.BoxGeometry(width + 0.16, 0.18, depth + 0.16),
      new THREE.MeshStandardMaterial({ color: 0x99958d, roughness: 0.9 }),
    );
    base.position.y = 0.09;
    group.add(base);

    // Main walls
    const body = new THREE.Mesh(new THREE.BoxGeometry(width, height, depth), wallMat);
    body.position.y = 0.18 + height / 2;
    group.add(body);

    // Timber corner beams
    for (const sx of [-1, 1]) {
      for (const sz of [-1, 1]) {
        const beam = new THREE.Mesh(new THREE.BoxGeometry(0.11, height + 0.02, 0.11), timberMat);
        beam.position.set(sx * (width / 2 - 0.02), 0.18 + height / 2, sz * (depth / 2 - 0.02));
        group.add(beam);
      }
    }

    // Pitched roof
    const roof = new THREE.Mesh(
      new THREE.ConeGeometry(Math.max(width, depth) * 0.82, 0.78, 4),
      roofMat,
    );
    roof.position.y = 0.18 + height + 0.36;
    roof.rotation.y = Math.PI / 4;
    group.add(roof);

    // Chimney
    const chimney = new THREE.Mesh(
      new THREE.BoxGeometry(0.2, 0.48, 0.2),
      new THREE.MeshStandardMaterial({ color: 0x8d877f, roughness: 0.9 }),
    );
    chimney.position.set(width * 0.25, 0.18 + height + 0.42, -depth * 0.2);
    group.add(chimney);

    // Front arched doorway
    const door = new THREE.Mesh(new THREE.BoxGeometry(0.32, 0.46, 0.08), doorMat);
    door.position.set(0, 0.41, depth / 2 + 0.02);
    group.add(door);

    // Side glowing windows
    for (const sx of [-1, 1]) {
      const win = new THREE.Mesh(new THREE.BoxGeometry(0.06, 0.24, 0.24), windowMat);
      win.position.set(sx * (width / 2 + 0.01), 0.58, 0);
      group.add(win);
    }

    // Mill blades for Compound Interest Mill
    if (buildingType === "mill") {
      const hub = new THREE.Group();
      hub.position.set(0, 0.85, depth / 2 + 0.08);
      for (let i = 0; i < 4; i++) {
        const blade = new THREE.Mesh(new THREE.BoxGeometry(0.14, 0.72, 0.04), timberMat);
        blade.rotation.z = (i * Math.PI) / 2;
        blade.position.set(Math.sin(-blade.rotation.z) * 0.36, Math.cos(blade.rotation.z) * 0.36, 0);
        hub.add(blade);
      }
      hub.userData.isMillRotor = true;
      group.add(hub);
    }
  }

  tagOriginalMaterials(group);
  return group;
}

export function applyLockedHouseAppearance(root: THREE.Object3D): void {
  const slateTint = new THREE.Color(0x6d7785);
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh && obj.material instanceof THREE.MeshStandardMaterial) {
      obj.material = obj.material.clone();
      obj.material.color.lerp(slateTint, 0.56);
      obj.material.emissiveIntensity = 0.04;
      obj.material.roughness = Math.min(1, obj.material.roughness + 0.12);
    }
  });
}

export function createFloatingLockBadge(): THREE.Group {
  const lockGroup = new THREE.Group();
  const body = new THREE.Mesh(
    new THREE.BoxGeometry(0.46, 0.38, 0.18),
    new THREE.MeshStandardMaterial({
      color: 0xffca3a,
      emissive: 0xd99116,
      emissiveIntensity: 0.32,
      metalness: 0.25,
      roughness: 0.35,
    }),
  );
  lockGroup.add(body);

  const shackle = new THREE.Mesh(
    new THREE.TorusGeometry(0.15, 0.048, 8, 16, Math.PI),
    new THREE.MeshStandardMaterial({ color: 0xe6e9ef, metalness: 0.5, roughness: 0.3 }),
  );
  shackle.position.y = 0.22;
  lockGroup.add(shackle);

  lockGroup.userData.isFloatingLockBadge = true;
  return lockGroup;
}

export function createActiveUnitRing(): THREE.Mesh {
  const ring = new THREE.Mesh(
    new THREE.TorusGeometry(1.06, 0.055, 10, 32),
    new THREE.MeshStandardMaterial({
      color: 0xffd15c,
      emissive: 0xffae19,
      emissiveIntensity: 0.65,
      roughness: 0.3,
    }),
  );
  ring.rotation.x = Math.PI / 2;
  ring.position.y = 0.04;
  ring.userData.isActiveRing = true;
  return ring;
}

export function createReadyBlueprintPlot(): THREE.Group {
  const group = new THREE.Group();

  // Wooden deck
  const deckMat = new THREE.MeshStandardMaterial({ color: 0xb67a44, roughness: 0.82 });
  const deck = new THREE.Mesh(new THREE.BoxGeometry(1.7, 0.14, 1.45), deckMat);
  deck.position.y = 0.07;
  deck.castShadow = true;
  deck.receiveShadow = true;
  group.add(deck);

  // Corner posts
  for (const sx of [-0.78, 0.78]) {
    for (const sz of [-0.65, 0.65]) {
      const post = new THREE.Mesh(new THREE.BoxGeometry(0.12, 0.28, 0.12), deckMat);
      post.position.set(sx, 0.15, sz);
      post.castShadow = true;
      group.add(post);
    }
  }

  // Glowing blueprint scroll
  const blueprint = new THREE.Mesh(
    new THREE.BoxGeometry(1.18, 0.03, 0.92),
    new THREE.MeshStandardMaterial({
      color: 0x3596ff,
      emissive: 0x1d6fe0,
      emissiveIntensity: 0.45,
      roughness: 0.35,
    }),
  );
  blueprint.position.y = 0.16;
  group.add(blueprint);

  // Floating carpenter hammer
  const hammer = new THREE.Group();
  const handle = new THREE.Mesh(
    new THREE.CylinderGeometry(0.06, 0.07, 0.72, 8),
    new THREE.MeshStandardMaterial({ color: 0xd9924c, roughness: 0.7 }),
  );
  handle.position.y = -0.15;
  hammer.add(handle);

  const head = new THREE.Mesh(
    new THREE.BoxGeometry(0.46, 0.22, 0.22),
    new THREE.MeshStandardMaterial({ color: 0x8792a1, metalness: 0.45, roughness: 0.35 }),
  );
  head.position.y = 0.22;
  hammer.add(head);

  hammer.position.set(0.28, 0.76, 0.1);
  hammer.rotation.z = -0.55;
  hammer.userData.isFloatingHammer = true;
  group.add(hammer);

  tagOriginalMaterials(group);
  return group;
}

export function createLockedCloudBank(scale = 1): THREE.Group {
  const group = new THREE.Group();
  const cloudMat = new THREE.MeshStandardMaterial({
    color: 0xf7fbff,
    roughness: 0.9,
    transparent: true,
    opacity: 0.94,
  });

  const puffs: [number, number, number, number][] = [
    [-0.95, 0.42, 0.2, 0.62],
    [-0.35, 0.65, -0.15, 0.75],
    [0.35, 0.62, 0.1, 0.72],
    [0.95, 0.4, -0.1, 0.58],
    [0.0, 0.35, 0.55, 0.56],
    [0.05, 0.45, -0.55, 0.54],
  ];
  for (const [x, y, z, r] of puffs) {
    const puff = new THREE.Mesh(new THREE.SphereGeometry(r, 12, 10), cloudMat);
    puff.position.set(x, y, z);
    puff.castShadow = true;
    group.add(puff);
  }

  // Golden padlock badge floating on top
  const lockGroup = new THREE.Group();
  const body = new THREE.Mesh(
    new THREE.BoxGeometry(0.42, 0.36, 0.16),
    new THREE.MeshStandardMaterial({
      color: 0xffca3a,
      emissive: 0xd99116,
      emissiveIntensity: 0.28,
      metalness: 0.25,
      roughness: 0.35,
    }),
  );
  lockGroup.add(body);

  const shackle = new THREE.Mesh(
    new THREE.TorusGeometry(0.14, 0.045, 8, 16, Math.PI),
    new THREE.MeshStandardMaterial({ color: 0xe6e9ef, metalness: 0.5, roughness: 0.3 }),
  );
  shackle.position.y = 0.2;
  lockGroup.add(shackle);

  lockGroup.position.set(0, 1.38, 0.35);
  lockGroup.userData.isFloatingLock = true;
  group.add(lockGroup);

  group.scale.setScalar(scale);
  return group;
}

export function createSailboat(): THREE.Group {
  const boat = new THREE.Group();
  const hull = new THREE.Mesh(
    new THREE.ConeGeometry(0.24, 0.68, 6),
    new THREE.MeshStandardMaterial({ color: 0x9c6239, roughness: 0.8 }),
  );
  hull.rotation.x = Math.PI / 2;
  hull.scale.set(1, 1, 0.55);
  boat.add(hull);

  const mast = new THREE.Mesh(
    new THREE.CylinderGeometry(0.025, 0.03, 0.72, 6),
    new THREE.MeshStandardMaterial({ color: 0x6f4324, roughness: 0.9 }),
  );
  mast.position.y = 0.36;
  boat.add(mast);

  const sail = new THREE.Mesh(
    new THREE.ConeGeometry(0.28, 0.58, 3),
    new THREE.MeshStandardMaterial({ color: 0xfff8ea, roughness: 0.65 }),
  );
  sail.position.set(0.05, 0.42, 0.04);
  sail.scale.set(0.2, 1, 1);
  boat.add(sail);

  return boat;
}

const gltfLoader = new GLTFLoader();
const modelTemplateCache = new Map<string, Promise<THREE.Group>>();

function cloneModelWithUniqueMaterials(template: THREE.Group): THREE.Group {
  const clone = template.clone(true);
  clone.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      if (Array.isArray(obj.material)) {
        obj.material = obj.material.map((m) => m.clone());
      } else if (obj.material) {
        obj.material = obj.material.clone();
      }
    }
  });
  tagOriginalMaterials(clone);
  return clone;
}

export async function loadCustom3dModel(
  url: string,
  scale = 1.0,
  yOffset = 0.0,
): Promise<THREE.Group> {
  let promise = modelTemplateCache.get(url);
  if (!promise) {
    promise = new Promise<THREE.Group>((resolve, reject) => {
      gltfLoader.load(
        url,
        (gltf) => {
          const root = new THREE.Group();
          const model = gltf.scene;
          const uniqueTextures = new Set<THREE.Texture>();
          model.traverse((obj) => {
            if (!(obj instanceof THREE.Mesh)) return;
            const mats = Array.isArray(obj.material)
              ? obj.material
              : obj.material
                ? [obj.material]
                : [];
            for (const mat of mats) {
              if (!(mat instanceof THREE.MeshStandardMaterial)) continue;
              for (const tex of [
                mat.map,
                mat.normalMap,
                mat.roughnessMap,
                mat.metalnessMap,
                mat.emissiveMap,
                mat.aoMap,
              ]) {
                if (tex) uniqueTextures.add(tex);
              }
            }
          });
          const box = new THREE.Box3().setFromObject(model);
          const size = new THREE.Vector3();
          const center = new THREE.Vector3();
          box.getSize(size);
          box.getCenter(center);

          const maxDim = Math.max(size.x, size.y, size.z, 0.001);
          const normFactor = 1.55 / maxDim;
          model.scale.setScalar(normFactor);
          model.position.set(
            -center.x * normFactor,
            -box.min.y * normFactor,
            -center.z * normFactor,
          );
          root.add(model);

          void Promise.all(
            Array.from(uniqueTextures).map((tex) =>
              downscaleTextureInPlace(tex, QUALITY.maxCustomModelTextureSize),
            ),
          )
            .then(() => resolve(root))
            .catch(reject);
        },
        undefined,
        (err) => {
          modelTemplateCache.delete(url);
          reject(err);
        },
      );
    });
    modelTemplateCache.set(url, promise);
  }

  const template = await promise;
  const instance = cloneModelWithUniqueMaterials(template);
  instance.scale.setScalar(scale);
  instance.position.y = yOffset;
  tagOriginalMaterials(instance);
  return instance;
}
