import * as THREE from "three";
import type { BiomeType } from "../types";
import {
  createContactShadowDisc,
  isRoadAsset,
  isWaterDecorAsset,
  loadBuiltInBuilding,
  loadDecorAsset,
} from "./modelLibrary";
import { QUALITY } from "./quality";
import {
  addStorybookLighting,
  BIOME_PALETTES,
  createBuildingMesh,
  loadCustom3dModel,
} from "./sceneUtils";

export interface AssetPreviewRequest {
  key: string;
  buildingType: string;
  decorAssetType?: string | null;
  customModelUrl?: string | null;
  customModelScale?: number | null;
  customModelYOffset?: number | null;
  biome?: BiomeType;
}

interface OffscreenStudio {
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  pedestalTopMat: THREE.MeshStandardMaterial;
  shadowDisc: THREE.Mesh;
  disposeLighting: () => void;
  disposeStaticObjects: () => void;
}

const THUMB_SIZE = QUALITY.lowPower ? 128 : 256;
const thumbnailCache = new Map<string, string>();
const inFlight = new Map<string, Promise<string>>();
let renderQueue: Promise<void> = Promise.resolve();
let studio: OffscreenStudio | null = null;
let idleReleaseTimer: ReturnType<typeof setTimeout> | null = null;

function clearIdleReleaseTimer(): void {
  if (idleReleaseTimer !== null) {
    clearTimeout(idleReleaseTimer);
    idleReleaseTimer = null;
  }
}

function releaseStudio(): void {
  clearIdleReleaseTimer();
  if (!studio) return;
  const st = studio;
  studio = null;
  st.disposeStaticObjects();
  st.disposeLighting();
  st.renderer.dispose();
  st.renderer.forceContextLoss();
}

function scheduleStudioRelease(): void {
  clearIdleReleaseTimer();
  idleReleaseTimer = setTimeout(() => {
    idleReleaseTimer = null;
    if (inFlight.size === 0) {
      releaseStudio();
    }
  }, 1500);
}

function ensureStudio(): OffscreenStudio {
  clearIdleReleaseTimer();
  if (studio) return studio;

  const renderer = new THREE.WebGLRenderer({
    antialias: QUALITY.antialias,
    alpha: true,
    preserveDrawingBuffer: true,
    powerPreference: "high-performance",
  });
  renderer.setPixelRatio(1);
  renderer.setSize(THUMB_SIZE, THUMB_SIZE, false);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = QUALITY.shadowType;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.06;

  const scene = new THREE.Scene();
  const disposeLighting = addStorybookLighting(scene, renderer, 5);

  const camera = new THREE.PerspectiveCamera(34, 1, 0.1, 40);

  // Reusable circular clay pedestal
  const pedestalTopGeo = new THREE.CylinderGeometry(1.22, 1.28, 0.12, 32);
  const pedestalTopMat = new THREE.MeshStandardMaterial({
    color: BIOME_PALETTES.meadow.grass,
    roughness: 0.84,
  });
  const pedestalTop = new THREE.Mesh(pedestalTopGeo, pedestalTopMat);
  pedestalTop.position.y = -0.06;
  pedestalTop.receiveShadow = true;
  scene.add(pedestalTop);

  const pedestalRimGeo = new THREE.CylinderGeometry(1.27, 1.36, 0.14, 32);
  const pedestalRimMat = new THREE.MeshStandardMaterial({ color: 0xb79972, roughness: 0.9 });
  const pedestalRim = new THREE.Mesh(pedestalRimGeo, pedestalRimMat);
  pedestalRim.position.y = -0.17;
  pedestalRim.receiveShadow = true;
  scene.add(pedestalRim);

  const shadowDisc = createContactShadowDisc(1.12, 0.36);
  shadowDisc.position.y = 0.012;
  scene.add(shadowDisc);

  const disposeStaticObjects = () => {
    scene.remove(pedestalTop, pedestalRim, shadowDisc);
    pedestalTopGeo.dispose();
    pedestalTopMat.dispose();
    pedestalRimGeo.dispose();
    pedestalRimMat.dispose();
    shadowDisc.geometry.dispose();
    if (Array.isArray(shadowDisc.material)) {
      shadowDisc.material.forEach((m) => m.dispose());
    } else {
      shadowDisc.material.dispose();
    }
  };

  studio = {
    renderer,
    scene,
    camera,
    pedestalTopMat,
    shadowDisc,
    disposeLighting,
    disposeStaticObjects,
  };
  return studio;
}

function disposeMaterialsOnly(root: THREE.Object3D): void {
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      if (Array.isArray(obj.material)) {
        obj.material.forEach((m) => m.dispose());
      } else if (obj.material) {
        obj.material.dispose();
      }
    }
  });
}

function disposeLocalGeometries(root: THREE.Object3D): void {
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      obj.geometry?.dispose();
    }
  });
}

async function renderThumbnailNow(req: AssetPreviewRequest): Promise<string> {
  const cached = thumbnailCache.get(req.key);
  if (cached) return cached;

  const st = ensureStudio();
  const biome: BiomeType = req.biome ?? "meadow";
  st.pedestalTopMat.color.setHex(BIOME_PALETTES[biome].grass);
  st.shadowDisc.visible = !(
    req.decorAssetType &&
    (isRoadAsset(req.decorAssetType) || isWaterDecorAsset(req.decorAssetType))
  );

  const holder = new THREE.Group();
  let localPlinth: THREE.Mesh | null = null;
  let fallbackMesh: THREE.Group | null = null;

  try {
    if (req.decorAssetType) {
      try {
        const loaded = await loadDecorAsset(req.decorAssetType, true);
        holder.add(loaded);
      } catch {
        fallbackMesh = createBuildingMesh("hut", biome);
        holder.add(fallbackMesh);
      }
    } else if (req.customModelUrl) {
      const plinthMat = new THREE.MeshStandardMaterial({ color: 0xa59e92, roughness: 0.9 });
      localPlinth = new THREE.Mesh(
        new THREE.CylinderGeometry(0.92, 1.02, 0.14, 24),
        plinthMat,
      );
      localPlinth.position.y = 0.07;
      localPlinth.receiveShadow = true;
      localPlinth.castShadow = true;
      holder.add(localPlinth);

      try {
        const loaded = await loadCustom3dModel(
          req.customModelUrl,
          req.customModelScale ?? 1.0,
          (req.customModelYOffset ?? 0.0) + 0.14,
        );
        holder.add(loaded);
      } catch {
        fallbackMesh = createBuildingMesh(req.buildingType, biome);
        holder.add(fallbackMesh);
      }
    } else {
      try {
        const loaded = await loadBuiltInBuilding(req.buildingType);
        holder.add(loaded);
      } catch {
        fallbackMesh = createBuildingMesh(req.buildingType, biome);
        holder.add(fallbackMesh);
      }
    }

    st.scene.add(holder);
    holder.updateMatrixWorld(true);

    const box = new THREE.Box3().setFromObject(holder);
    const size = new THREE.Vector3();
    const center = new THREE.Vector3();
    box.getSize(size);
    box.getCenter(center);

    const radius = Math.max(size.length() * 0.5, 0.95);
    const fovRad = THREE.MathUtils.degToRad(st.camera.fov);
    const dist = (radius / Math.sin(fovRad * 0.5)) * 0.88;

    const azimuth = THREE.MathUtils.degToRad(35);
    const elevation = THREE.MathUtils.degToRad(size.y < 0.35 ? 40 : 28);
    const horiz = Math.cos(elevation) * dist;

    st.camera.position.set(
      center.x + Math.sin(azimuth) * horiz,
      center.y + Math.sin(elevation) * dist,
      center.z + Math.cos(azimuth) * horiz,
    );
    st.camera.lookAt(center.x, center.y * 0.96, center.z);
    st.camera.updateMatrixWorld(true);

    st.renderer.render(st.scene, st.camera);
    const dataUrl = st.renderer.domElement.toDataURL("image/png");
    thumbnailCache.set(req.key, dataUrl);
    return dataUrl;
  } finally {
    st.scene.remove(holder);
    disposeMaterialsOnly(holder);
    if (localPlinth) {
      localPlinth.geometry.dispose();
    }
    if (fallbackMesh) {
      disposeLocalGeometries(fallbackMesh);
    }
  }
}

export function renderAssetThumbnail(req: AssetPreviewRequest): Promise<string> {
  const cached = thumbnailCache.get(req.key);
  if (cached) return Promise.resolve(cached);

  const existing = inFlight.get(req.key);
  if (existing) return existing;

  clearIdleReleaseTimer();

  const job = renderQueue
    .catch(() => undefined)
    .then(() => renderThumbnailNow(req))
    .finally(() => {
      inFlight.delete(req.key);
      if (inFlight.size === 0) {
        scheduleStudioRelease();
      }
    });

  renderQueue = job.then(
    () => undefined,
    () => undefined,
  );
  inFlight.set(req.key, job);
  return job;
}
