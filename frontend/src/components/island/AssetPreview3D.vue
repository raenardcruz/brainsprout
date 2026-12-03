<template>
  <div class="preview-stage" :aria-label="title ? `3D preview of ${title}` : '3D asset preview'">
    <div ref="hostRef" class="canvas-host"></div>

    <div v-if="loading" class="preview-loading">
      <div class="spinner"></div>
    </div>

    <div class="drag-badge">
      <span>🔄</span>
      <span>Drag to rotate</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from "vue";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type { BiomeType } from "../../types";
import {
  createContactShadowDisc,
  isRoadAsset,
  isWaterDecorAsset,
  loadBuiltInBuilding,
  loadDecorAsset,
} from "../../three/modelLibrary";
import { initialPixelRatio, QUALITY } from "../../three/quality";
import {
  addStorybookLighting,
  BIOME_PALETTES,
  createBuildingMesh,
  loadCustom3dModel,
} from "../../three/sceneUtils";

const props = defineProps<{
  buildingType: string;
  decorAssetType?: string | null;
  customModelUrl?: string | null;
  customModelScale?: number | null;
  customModelYOffset?: number | null;
  biome: BiomeType;
  title?: string;
}>();

const hostRef = ref<HTMLElement | null>(null);
const loading = ref(true);

let renderer: THREE.WebGLRenderer | null = null;
let scene: THREE.Scene | null = null;
let camera: THREE.PerspectiveCamera | null = null;
let controls: OrbitControls | null = null;
let resizeObserver: ResizeObserver | null = null;
let disposeLighting: (() => void) | null = null;
let animFrame = 0;

let pedestalTopMat: THREE.MeshStandardMaterial | null = null;
let pedestalTopGeo: THREE.CylinderGeometry | null = null;
let pedestalRimMat: THREE.MeshStandardMaterial | null = null;
let pedestalRimGeo: THREE.CylinderGeometry | null = null;
let shadowDisc: THREE.Mesh | null = null;

let activeHolder: THREE.Group | null = null;
let activeLocalPlinth: THREE.Mesh | null = null;
let activeFallbackGroup: THREE.Group | null = null;
let loadToken = 0;
let contextLost = false;

function handleContextLost(ev: Event): void {
  ev.preventDefault();
  contextLost = true;
}

function handleContextRestored(): void {
  contextLost = false;
  if (renderer) {
    renderer.shadowMap.needsUpdate = true;
  }
  void loadPreviewModel();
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

function clearActiveAsset(): void {
  if (scene && activeHolder) {
    scene.remove(activeHolder);
    disposeMaterialsOnly(activeHolder);
  }
  if (activeLocalPlinth) {
    activeLocalPlinth.geometry.dispose();
    activeLocalPlinth = null;
  }
  if (activeFallbackGroup) {
    disposeLocalGeometries(activeFallbackGroup);
    activeFallbackGroup = null;
  }
  activeHolder = null;
}

function frameAsset(holder: THREE.Group): void {
  if (!camera || !controls) return;
  holder.updateMatrixWorld(true);
  const box = new THREE.Box3().setFromObject(holder);
  const size = new THREE.Vector3();
  const center = new THREE.Vector3();
  box.getSize(size);
  box.getCenter(center);

  const radius = Math.max(size.length() * 0.5, 0.95);
  const fovRad = THREE.MathUtils.degToRad(camera.fov);
  const dist = (radius / Math.sin(fovRad * 0.5)) * 0.92;

  const azimuth = THREE.MathUtils.degToRad(34);
  const elevation = THREE.MathUtils.degToRad(size.y < 0.35 ? 40 : 26);
  const horiz = Math.cos(elevation) * dist;

  controls.target.set(center.x, center.y * 0.95, center.z);
  camera.position.set(
    center.x + Math.sin(azimuth) * horiz,
    center.y + Math.sin(elevation) * dist,
    center.z + Math.cos(azimuth) * horiz,
  );
  controls.minDistance = Math.max(1.4, dist * 0.48);
  controls.maxDistance = Math.max(5.5, dist * 2.1);
  controls.update();
}

async function loadPreviewModel(): Promise<void> {
  if (!scene) return;
  const myToken = ++loadToken;
  loading.value = true;

  if (pedestalTopMat) {
    pedestalTopMat.color.setHex(BIOME_PALETTES[props.biome].grass);
  }
  if (shadowDisc) {
    shadowDisc.visible = !(
      props.decorAssetType &&
      (isRoadAsset(props.decorAssetType) || isWaterDecorAsset(props.decorAssetType))
    );
  }

  const holder = new THREE.Group();
  let localPlinth: THREE.Mesh | null = null;
  let fallbackGroup: THREE.Group | null = null;

  try {
    if (props.decorAssetType) {
      try {
        const loaded = await loadDecorAsset(props.decorAssetType, true);
        holder.add(loaded);
      } catch {
        fallbackGroup = createBuildingMesh("hut", props.biome);
        holder.add(fallbackGroup);
      }
    } else if (props.customModelUrl) {
      localPlinth = new THREE.Mesh(
        new THREE.CylinderGeometry(0.92, 1.02, 0.14, 24),
        new THREE.MeshStandardMaterial({ color: 0xa59e92, roughness: 0.9 }),
      );
      localPlinth.position.y = 0.07;
      localPlinth.receiveShadow = true;
      localPlinth.castShadow = true;
      holder.add(localPlinth);

      try {
        const loaded = await loadCustom3dModel(
          props.customModelUrl,
          props.customModelScale ?? 1.0,
          (props.customModelYOffset ?? 0.0) + 0.14,
        );
        holder.add(loaded);
      } catch {
        fallbackGroup = createBuildingMesh(props.buildingType, props.biome);
        holder.add(fallbackGroup);
      }
    } else {
      try {
        const loaded = await loadBuiltInBuilding(props.buildingType);
        holder.add(loaded);
      } catch {
        fallbackGroup = createBuildingMesh(props.buildingType, props.biome);
        holder.add(fallbackGroup);
      }
    }

    if (myToken !== loadToken || !scene) {
      disposeMaterialsOnly(holder);
      if (localPlinth) localPlinth.geometry.dispose();
      if (fallbackGroup) disposeLocalGeometries(fallbackGroup);
      return;
    }

    clearActiveAsset();
    activeHolder = holder;
    activeLocalPlinth = localPlinth;
    activeFallbackGroup = fallbackGroup;
    scene.add(holder);
    frameAsset(holder);
  } finally {
    if (myToken === loadToken) {
      loading.value = false;
    }
  }
}

function updateSize(): void {
  const host = hostRef.value;
  if (!host || !renderer || !camera) return;
  const w = Math.max(1, host.clientWidth);
  const h = Math.max(1, host.clientHeight);
  camera.aspect = w / h;
  camera.updateProjectionMatrix();
  renderer.setSize(w, h, false);
}

onMounted(() => {
  const host = hostRef.value;
  if (!host) return;

  const w = Math.max(1, host.clientWidth);
  const h = Math.max(1, host.clientHeight);

  scene = new THREE.Scene();
  camera = new THREE.PerspectiveCamera(35, w / h, 0.1, 40);

  renderer = new THREE.WebGLRenderer({
    antialias: QUALITY.antialias,
    alpha: true,
    powerPreference: "high-performance",
  });
  renderer.setPixelRatio(initialPixelRatio());
  renderer.setSize(w, h, false);
  renderer.outputColorSpace = THREE.SRGBColorSpace;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = QUALITY.shadowType;
  renderer.toneMapping = THREE.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.06;
  renderer.domElement.style.width = "100%";
  renderer.domElement.style.height = "100%";
  renderer.domElement.style.display = "block";
  renderer.domElement.addEventListener("webglcontextlost", handleContextLost);
  renderer.domElement.addEventListener("webglcontextrestored", handleContextRestored);
  host.appendChild(renderer.domElement);

  disposeLighting = addStorybookLighting(scene, renderer, 5);

  pedestalTopGeo = new THREE.CylinderGeometry(1.22, 1.28, 0.12, 32);
  pedestalTopMat = new THREE.MeshStandardMaterial({
    color: BIOME_PALETTES[props.biome].grass,
    roughness: 0.84,
  });
  const pedestalTop = new THREE.Mesh(pedestalTopGeo, pedestalTopMat);
  pedestalTop.position.y = -0.06;
  pedestalTop.receiveShadow = true;
  scene.add(pedestalTop);

  pedestalRimGeo = new THREE.CylinderGeometry(1.27, 1.36, 0.14, 32);
  pedestalRimMat = new THREE.MeshStandardMaterial({ color: 0xb79972, roughness: 0.9 });
  const pedestalRim = new THREE.Mesh(pedestalRimGeo, pedestalRimMat);
  pedestalRim.position.y = -0.17;
  pedestalRim.receiveShadow = true;
  scene.add(pedestalRim);

  shadowDisc = createContactShadowDisc(1.12, 0.36);
  shadowDisc.position.y = 0.012;
  scene.add(shadowDisc);

  controls = new OrbitControls(camera, renderer.domElement);
  controls.enablePan = false;
  controls.enableDamping = true;
  controls.dampingFactor = 0.08;
  controls.autoRotate = true;
  controls.autoRotateSpeed = 1.6;
  controls.maxPolarAngle = Math.PI / 2.08;
  controls.minPolarAngle = 0.25;

  resizeObserver = new ResizeObserver(() => updateSize());
  resizeObserver.observe(host);

  void loadPreviewModel();

  const clock = new THREE.Clock();
  const animate = () => {
    animFrame = requestAnimationFrame(animate);
    if (document.hidden || contextLost) {
      clock.getDelta();
      return;
    }
    const elapsed = clock.elapsedTime;
    clock.getDelta();

    activeHolder?.traverse((obj) => {
      if (obj.userData.isMillRotor) {
        obj.rotation.z = elapsed * 1.1;
      }
    });

    controls?.update();
    if (renderer && scene && camera) {
      renderer.render(scene, camera);
    }
  };
  animate();
});

watch(
  () => [
    props.buildingType,
    props.decorAssetType,
    props.customModelUrl,
    props.customModelScale,
    props.customModelYOffset,
    props.biome,
  ],
  () => {
    void loadPreviewModel();
  },
);

onBeforeUnmount(() => {
  loadToken++;
  cancelAnimationFrame(animFrame);
  resizeObserver?.disconnect();
  resizeObserver = null;
  clearActiveAsset();
  pedestalTopGeo?.dispose();
  pedestalTopMat?.dispose();
  pedestalRimGeo?.dispose();
  pedestalRimMat?.dispose();
  if (shadowDisc) {
    shadowDisc.geometry.dispose();
    if (Array.isArray(shadowDisc.material)) {
      shadowDisc.material.forEach((m) => m.dispose());
    } else {
      shadowDisc.material.dispose();
    }
  }
  disposeLighting?.();
  controls?.dispose();
  renderer?.domElement.removeEventListener("webglcontextlost", handleContextLost);
  renderer?.domElement.removeEventListener("webglcontextrestored", handleContextRestored);
  renderer?.dispose();
  renderer?.domElement.remove();
});
</script>

<style scoped>
.preview-stage {
  position: relative;
  width: 100%;
  height: 210px;
  border-radius: 18px;
  border: 2px solid var(--bs-border);
  background: linear-gradient(180deg, #E0F2FE 0%, #F5F8F6 100%);
  overflow: hidden;
}

.canvas-host {
  width: 100%;
  height: 100%;
  cursor: grab;
}

.canvas-host:active {
  cursor: grabbing;
}

.preview-loading {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(255, 255, 255, 0.55);
  pointer-events: none;
}

.spinner {
  width: 26px;
  height: 26px;
  border: 3px solid var(--bs-border);
  border-top-color: var(--bs-emerald);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

.drag-badge {
  position: absolute;
  right: 10px;
  bottom: 10px;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 4px 9px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.92);
  border: 1.5px solid var(--bs-border);
  font-size: 11px;
  font-weight: 700;
  color: var(--bs-ink-muted);
  pointer-events: none;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
