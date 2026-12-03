import * as THREE from "three";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import type { BiomeType } from "../types";
import { disposeDiscardedTexture, downscaleTextureInPlace, QUALITY } from "./quality";
import { tagOriginalMaterials } from "./sceneUtils";

export const KNOWN_BUILDING_TYPES = new Set([
  "hut",
  "workshop",
  "library",
  "villa",
  "mill",
  "lighthouse",
  "citadel",
  "watchtower",
  "lantern_arch",
  "gazebo",
  "fountain",
  "forge",
  "wharf",
  "keep",
  "plaza",
  "courtyard",
  "glacier",
  "lodge",
  "summit",
  "observatory",
  "greenhouse",
  "pagoda",
  "clocktower",
  "atelier",
  "upgrade_storybook_1",
  "upgrade_storybook_2",
  "upgrade_storybook_3",
  "upgrade_coastal_1",
  "upgrade_coastal_2",
  "upgrade_coastal_3",
  "upgrade_scholar_1",
  "upgrade_scholar_2",
  "upgrade_scholar_3",
]);

export type UpgradeTrack = "storybook" | "coastal" | "scholar";

export function upgradeTrackForBuilding(buildingType: string): UpgradeTrack {
  switch (buildingType) {
    case "villa":
    case "wharf":
    case "plaza":
    case "courtyard":
    case "greenhouse":
    case "pagoda":
    case "lighthouse":
      return "coastal";
    case "library":
    case "citadel":
    case "keep":
    case "forge":
    case "glacier":
    case "summit":
    case "observatory":
    case "clocktower":
      return "scholar";
    default:
      return "storybook";
  }
}

export function resolveBuildingModelKey(buildingType: string, upgradeLevel = 0): string {
  const lvl = Math.max(0, Math.min(3, Math.floor(upgradeLevel || 0)));
  if (lvl <= 0) {
    return KNOWN_BUILDING_TYPES.has(buildingType) ? buildingType : "hut";
  }
  const track = upgradeTrackForBuilding(buildingType);
  return `upgrade_${track}_${lvl}`;
}

export function upgradeTierMeta(
  buildingType: string,
  targetLevel: number,
): { name: string; woodCost: number; stoneCost: number; modelKey: string } | null {
  const costs: Record<number, { wood: number; stone: number }> = {
    1: { wood: 15, stone: 10 },
    2: { wood: 30, stone: 25 },
    3: { wood: 50, stone: 40 },
  };
  const c = costs[targetLevel];
  if (!c) return null;
  const track = upgradeTrackForBuilding(buildingType);
  const names: Record<UpgradeTrack, Record<number, string>> = {
    storybook: {
      1: "Two-Story Timber Townhouse",
      2: "Grand Guild Manor",
      3: "Enchanted Spire Palace",
    },
    coastal: {
      1: "Sunlit Terrace Villa",
      2: "Botanical Pavilion Tower",
      3: "Imperial Harbor Palace",
    },
    scholar: {
      1: "Stone Academy Hall",
      2: "Arcane Observatory Tower",
      3: "Celestial Cathedral Academy",
    },
  };
  return {
    name: names[track][targetLevel] ?? `Tier ${targetLevel} Building`,
    woodCost: c.wood,
    stoneCost: c.stone,
    modelKey: `upgrade_${track}_${targetLevel}`,
  };
}

export type DecorCategory = "foliage" | "props" | "roads" | "water" | "stairs";

export interface DecorCatalogItem {
  asset_type: string;
  category: DecorCategory;
  name: string;
  description: string;
  icon: string;
  modularTile?: boolean;
}

export const DECOR_CATALOG: DecorCatalogItem[] = [
  {
    asset_type: "tree_meadow",
    category: "foliage",
    name: "Apple Meadow Tree",
    description: "Lush clay broadleaf tree dotted with bright apples.",
    icon: "🌳",
  },
  {
    asset_type: "tree_autumn",
    category: "foliage",
    name: "Amber Autumn Maple",
    description: "Warm golden-amber canopy tree.",
    icon: "🍁",
  },
  {
    asset_type: "tree_tropical",
    category: "foliage",
    name: "Coastal Coconut Palm",
    description: "Swaying tropical palm with coconuts at the crown.",
    icon: "🌴",
  },
  {
    asset_type: "tree_alpine",
    category: "foliage",
    name: "Snow-Dusted Pine",
    description: "Tiered evergreen fir capped with fresh snow.",
    icon: "🌲",
  },
  {
    asset_type: "bush_flowers",
    category: "foliage",
    name: "Wildflower Hedge",
    description: "Blooming berry-bright shrub for garden paths.",
    icon: "🌸",
  },
  {
    asset_type: "stepping_stone",
    category: "props",
    name: "Stepping Stone",
    description: "Smooth flat river stone for island walkways.",
    icon: "🪨",
  },
  {
    asset_type: "pond_rocks",
    category: "props",
    name: "Mossy Pond Rocks",
    description: "Cluster of sculpted boulders for shore edges.",
    icon: "🪨",
  },
  {
    asset_type: "coral_rocks",
    category: "props",
    name: "Coral Tidepool Rock",
    description: "Coastal stone crowned with pastel reef coral.",
    icon: "🪸",
  },
  {
    asset_type: "harbor_lamp",
    category: "props",
    name: "Harbor Lantern Post",
    description: "Wrought-iron coastal lamppost with warm amber glow.",
    icon: "🏮",
  },
  {
    asset_type: "beach_umbrella",
    category: "props",
    name: "Sunlit Beach Umbrella",
    description: "Striped coastal parasol for sandy coves.",
    icon: "🏖️",
  },
  {
    asset_type: "cargo_crates",
    category: "props",
    name: "Supply Crates & Barrel",
    description: "Timber harbor cargo stack and banded barrel.",
    icon: "📦",
  },
  {
    asset_type: "glacier_crystal",
    category: "props",
    name: "Frost Crystal Cluster",
    description: "Glowing translucent ice shards nested in snow.",
    icon: "💎",
  },
  {
    asset_type: "lily_pad",
    category: "props",
    name: "Blooming Lily Pad",
    description: "Pink lotus blossom resting on a broad lily leaf.",
    icon: "🪷",
  },
  {
    asset_type: "wooden_bridge",
    category: "props",
    name: "Timber Footbridge",
    description: "Arched wooden bridge with curved handrails.",
    icon: "🌉",
  },
  // Roads & Plazas
  {
    asset_type: "road_straight",
    category: "roads",
    name: "Cobble Road (Straight)",
    description: "Modular paved stone road tile with poured-concrete curbs.",
    icon: "🛣️",
    modularTile: true,
  },
  {
    asset_type: "road_curve",
    category: "roads",
    name: "Cobble Road (Corner)",
    description: "Smooth 90° curved cobblestone turn with matching curbs.",
    icon: "↪️",
    modularTile: true,
  },
  {
    asset_type: "road_t_junction",
    category: "roads",
    name: "Cobble Road (T-Junction)",
    description: "Three-way branching road intersection with curved curb returns.",
    icon: "🔱",
    modularTile: true,
  },
  {
    asset_type: "road_crossroad",
    category: "roads",
    name: "Cobble Road (Crossroad)",
    description: "Four-way village intersection with central stone medallion.",
    icon: "✚",
    modularTile: true,
  },
  {
    asset_type: "road_plaza",
    category: "roads",
    name: "Town Square Plaza",
    description: "Circular paved courtyard framed by a raised concrete curb ring.",
    icon: "⭕",
  },
  // Bodies of Water
  {
    asset_type: "water_pond",
    category: "water",
    name: "Garden Pond",
    description: "Sculpted clear-water pond rimmed with river stones and reeds.",
    icon: "💧",
  },
  {
    asset_type: "water_lake",
    category: "water",
    name: "Island Lake",
    description: "Wide sandy-banked lagoon lake for scenic coastal coves.",
    icon: "🌊",
  },
  {
    asset_type: "water_stream_straight",
    category: "water",
    name: "Brook Stream (Straight)",
    description: "Flowing modular stream channel bordered by pebble embankments.",
    icon: "〰️",
    modularTile: true,
  },
  {
    asset_type: "water_stream_curve",
    category: "water",
    name: "Brook Stream (Bend)",
    description: "90° winding brook segment that connects seamlessly to streams.",
    icon: "↩️",
    modularTile: true,
  },
  {
    asset_type: "water_waterfall_pool",
    category: "water",
    name: "Cascade Waterfall Pool",
    description: "Mossy rockery cascade pouring down into a sparkling plunge pool.",
    icon: "🏞️",
  },
  // Concrete Stairs
  {
    asset_type: "concrete_stairs",
    category: "stairs",
    name: "Concrete Staircase",
    description: "7-step poured-concrete hillside stairs with cheek walls & steel rails.",
    icon: "🪜",
  },
  {
    asset_type: "concrete_stairs_short",
    category: "stairs",
    name: "Garden Concrete Steps",
    description: "Compact 4-step architectural concrete stairs for gentle terraces.",
    icon: "📐",
  },
];

export function isRoadAsset(assetType: string): boolean {
  return assetType.startsWith("road_");
}

export function isWaterDecorAsset(assetType: string): boolean {
  return assetType.startsWith("water_");
}

export function isStairsAsset(assetType: string): boolean {
  return assetType.startsWith("concrete_stairs");
}

export function isModularTileAsset(assetType: string): boolean {
  return Boolean(DECOR_CATALOG.find((d) => d.asset_type === assetType)?.modularTile);
}

export function isLandscapeAsset(assetType: string): boolean {
  return isRoadAsset(assetType) || isWaterDecorAsset(assetType) || isStairsAsset(assetType);
}

export function decorModelUrl(assetType: string): string {
  const item = DECOR_CATALOG.find((d) => d.asset_type === assetType);
  const isFoliage =
    item?.category === "foliage" || assetType.startsWith("tree_") || assetType === "bush_flowers";
  const folder = isFoliage ? "foliage" : "props";
  return `/models/${folder}/${assetType}.glb`;
}

export function loadDecorAsset(
  assetType: string,
  cloneMaterials = false,
  priority = 3,
): Promise<THREE.Group> {
  return loadBuiltInAsset(decorModelUrl(assetType), cloneMaterials, priority);
}

export function buildingModelUrl(buildingType: string): string {
  const safe = KNOWN_BUILDING_TYPES.has(buildingType) ? buildingType : "hut";
  return `/models/buildings/${safe}.glb`;
}

export function foliageModelUrl(name: string): string {
  return `/models/foliage/${name}.glb`;
}

export function propModelUrl(name: string): string {
  return `/models/props/${name}.glb`;
}

export function terrainModelUrl(biome: BiomeType): string {
  return `/models/terrains/island_${biome}.glb`;
}

const loader = new GLTFLoader();
const templateCache = new Map<string, Promise<THREE.Group>>();
const sharedTextureCache = new Map<string, Promise<THREE.Texture>>();

const TEXTURE_SLOTS = [
  "map",
  "normalMap",
  "roughnessMap",
  "metalnessMap",
  "emissiveMap",
  "aoMap",
] as const;

interface QueuedLoadTask {
  url: string;
  priority: number;
  start: () => void;
}

let activeGltfLoads = 0;
const gltfLoadQueue: QueuedLoadTask[] = [];

function drainGltfQueue(): void {
  while (activeGltfLoads < QUALITY.maxConcurrentGltfLoads && gltfLoadQueue.length > 0) {
    let bestIdx = 0;
    for (let i = 1; i < gltfLoadQueue.length; i++) {
      if (gltfLoadQueue[i].priority < gltfLoadQueue[bestIdx].priority) {
        bestIdx = i;
      }
    }
    const [next] = gltfLoadQueue.splice(bestIdx, 1);
    activeGltfLoads++;
    next.start();
  }
}

function runWithGltfSemaphore<T>(
  url: string,
  priority: number,
  task: () => Promise<T>,
): Promise<T> {
  if (activeGltfLoads < QUALITY.maxConcurrentGltfLoads) {
    activeGltfLoads++;
    return task().finally(() => {
      activeGltfLoads--;
      drainGltfQueue();
    });
  }
  // If this URL is already pending at a lower priority, promote it
  const existing = gltfLoadQueue.find((q) => q.url === url);
  if (existing && priority < existing.priority) {
    existing.priority = priority;
  }
  return new Promise<T>((resolve, reject) => {
    gltfLoadQueue.push({
      url,
      priority,
      start: () => {
        task()
          .then(resolve, reject)
          .finally(() => {
            activeGltfLoads--;
            drainGltfQueue();
          });
      },
    });
  });
}

function cloneAssetInstance(template: THREE.Group, cloneMaterials: boolean): THREE.Group {
  const clone = template.clone(true);
  clone.traverse((obj) => {
    if (obj.name.includes("MillRotor")) {
      obj.userData.isMillRotor = true;
    }
    if (obj instanceof THREE.Mesh) {
      obj.castShadow = true;
      obj.receiveShadow = true;
      if (cloneMaterials) {
        if (Array.isArray(obj.material)) {
          obj.material = obj.material.map((m) => m.clone());
        } else if (obj.material) {
          obj.material = obj.material.clone();
        }
      }
    }
  });
  tagOriginalMaterials(clone);
  return clone;
}

export async function loadBuiltInAsset(
  url: string,
  cloneMaterials = false,
  priority = 2,
): Promise<THREE.Group> {
  // Promote any still-queued request if a higher-priority caller needs it now
  const queued = gltfLoadQueue.find((q) => q.url === url);
  if (queued && priority < queued.priority) {
    queued.priority = priority;
  }

  let promise = templateCache.get(url);
  if (!promise) {
    const maxDim = url.includes("/terrains/")
      ? QUALITY.maxTerrainTextureSize
      : QUALITY.maxModelTextureSize;

    promise = runWithGltfSemaphore(
      url,
      priority,
      () =>
        new Promise<THREE.Group>((resolve, reject) => {
          loader.load(
            url,
            (gltf) => {
              const root = gltf.scene;
              const originalTextures = new Set<THREE.Texture>();
              const localPromises = new Map<THREE.Texture, Promise<THREE.Texture>>();
              const tasks: Promise<void>[] = [];

              root.traverse((obj) => {
                if (!(obj instanceof THREE.Mesh)) return;
                obj.castShadow = true;
                obj.receiveShadow = true;
                const mats = Array.isArray(obj.material)
                  ? obj.material
                  : obj.material
                    ? [obj.material]
                    : [];

                for (const mat of mats) {
                  if (!(mat instanceof THREE.MeshStandardMaterial)) continue;
                  for (const slot of TEXTURE_SLOTS) {
                    const origTex = mat[slot];
                    if (!origTex) continue;
                    originalTextures.add(origTex);

                    if (mat.name) {
                      const cacheKey = `${mat.name}::${slot}`;
                      let p = sharedTextureCache.get(cacheKey);
                      if (!p) {
                        let localP = localPromises.get(origTex);
                        if (!localP) {
                          localP = downscaleTextureInPlace(origTex, maxDim).then(() => origTex);
                          localPromises.set(origTex, localP);
                        }
                        p = localP;
                        sharedTextureCache.set(cacheKey, p);
                      }
                      tasks.push(
                        p.then((canonicalTex) => {
                          mat[slot] = canonicalTex;
                        }),
                      );
                    } else {
                      let localP = localPromises.get(origTex);
                      if (!localP) {
                        localP = downscaleTextureInPlace(origTex, maxDim).then(() => origTex);
                        localPromises.set(origTex, localP);
                      }
                      tasks.push(
                        localP.then((canonicalTex) => {
                          mat[slot] = canonicalTex;
                        }),
                      );
                    }
                  }
                }
              });

              void Promise.all(tasks)
                .then(() => {
                  const keptTextures = new Set<THREE.Texture>();
                  root.traverse((obj) => {
                    if (!(obj instanceof THREE.Mesh)) return;
                    const mats = Array.isArray(obj.material)
                      ? obj.material
                      : obj.material
                        ? [obj.material]
                        : [];
                    for (const mat of mats) {
                      if (!(mat instanceof THREE.MeshStandardMaterial)) continue;
                      for (const slot of TEXTURE_SLOTS) {
                        const tex = mat[slot];
                        if (tex) keptTextures.add(tex);
                      }
                    }
                  });
                  for (const tex of originalTextures) {
                    if (!keptTextures.has(tex)) {
                      disposeDiscardedTexture(tex);
                    }
                  }
                  resolve(root);
                })
                .catch(reject);
            },
            undefined,
            (err) => {
              reject(err);
            },
          );
        }),
    ).catch((err) => {
      templateCache.delete(url);
      throw err;
    });
    templateCache.set(url, promise);
  }

  const template = await promise;
  return cloneAssetInstance(template, cloneMaterials);
}

export function loadBuiltInBuilding(buildingType: string, priority = 1): Promise<THREE.Group> {
  return loadBuiltInAsset(buildingModelUrl(buildingType), true, priority);
}

export function loadFoliageAsset(name: string, priority = 3): Promise<THREE.Group> {
  return loadBuiltInAsset(foliageModelUrl(name), true, priority);
}

export function loadPropAsset(
  name: string,
  cloneMaterials = true,
  priority = 3,
): Promise<THREE.Group> {
  return loadBuiltInAsset(propModelUrl(name), cloneMaterials, priority);
}

export function loadTerrainAsset(biome: BiomeType, priority = 0): Promise<THREE.Group> {
  return loadBuiltInAsset(terrainModelUrl(biome), false, priority);
}

let cachedShadowTex: THREE.CanvasTexture | null = null;

function getContactShadowTexture(): THREE.CanvasTexture {
  if (cachedShadowTex) return cachedShadowTex;
  const size = 128;
  const canvas = document.createElement("canvas");
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext("2d");
  if (ctx) {
    const grad = ctx.createRadialGradient(
      size * 0.5,
      size * 0.5,
      size * 0.08,
      size * 0.5,
      size * 0.5,
      size * 0.48,
    );
    grad.addColorStop(0.0, "rgba(18, 28, 36, 0.82)");
    grad.addColorStop(0.55, "rgba(18, 28, 36, 0.36)");
    grad.addColorStop(1.0, "rgba(18, 28, 36, 0.0)");
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, size, size);
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.needsUpdate = true;
  cachedShadowTex = tex;
  return tex;
}

/** Soft Animal Crossing ambient-occlusion contact shadow disc beneath structures and trees. */
export function createContactShadowDisc(radius = 1.05, opacity = 0.50): THREE.Mesh {
  const geo = new THREE.PlaneGeometry(radius * 2, radius * 2);
  geo.rotateX(-Math.PI / 2);
  const mat = new THREE.MeshBasicMaterial({
    map: getContactShadowTexture(),
    transparent: true,
    opacity,
    depthWrite: false,
    polygonOffset: true,
    polygonOffsetFactor: -1,
    polygonOffsetUnits: -1,
  });
  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.y = 0.015;
  mesh.renderOrder = 1;
  return mesh;
}
