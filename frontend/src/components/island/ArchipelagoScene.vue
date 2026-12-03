<template>
  <div class="scene-shell">
    <div ref="canvasHost" class="canvas-host"></div>

    <!-- Empty Archipelago Onboarding Card -->
    <div v-if="islands.length === 0" class="empty-ocean-overlay">
      <div class="card-chunky empty-card">
        <div class="empty-emoji">⛵✨</div>
        <h2 class="font-display text-2xl font-bold text-[#1E293B]">Your Archipelago Awaits</h2>
        <p class="text-sm font-semibold text-gray-500 mt-2 mb-5">
          Create any learning topic with AI, build one manually in Visual Studio, or enroll from the Public Library.
          Each unit becomes a 3D house on your island — complete levels in either Quest Path or 3D Island!
        </p>
        <div class="empty-actions">
          <RouterLink to="/" class="btn-3d btn-green px-5 py-2.5 text-xs">
            ✨ Create Topic
          </RouterLink>
          <RouterLink to="/studio/new" class="btn-3d btn-blue px-5 py-2.5 text-xs">
            ✏️ Visual Studio
          </RouterLink>
          <RouterLink to="/library" class="btn-3d btn-white px-5 py-2.5 text-xs">
            📚 Public Library
          </RouterLink>
        </div>
      </div>
    </div>

    <!-- Screen-projected HTML overlays -->
    <div class="overlay-layer">
      <template v-for="overlay in overlays" :key="overlay.island.id">
        <button
          v-if="overlay.visible && overlay.island.due_reviews_count > 0"
          class="cloud-badge"
          :class="{ 'is-compact': overlay.tier !== 'full' }"
          :style="{ left: `${overlay.badgeX}px`, top: `${overlay.badgeY}px` }"
          @click="$emit('select-island', overlay.island)"
          :title="`${overlay.island.due_reviews_count} foggy house(s) need review`"
        >
          <span aria-hidden="true">☁️</span>
          <span>{{ overlay.island.due_reviews_count }}</span>
          <span v-if="overlay.tier === 'full'" class="cloud-sub">Fog</span>
        </button>

        <button
          v-if="overlay.visible && overlay.tier !== 'hidden'"
          class="storybook-pill island-label"
          :class="`tier-${overlay.tier}`"
          :style="{ left: `${overlay.labelX}px`, top: `${overlay.labelY}px` }"
          :title="overlay.island.title"
          @click="$emit('select-island', overlay.island)"
        >
          <span class="island-emoji">{{ overlay.island.icon_emoji }}</span>
          <span v-if="overlay.tier !== 'icon'" class="island-name">{{ overlay.island.title }}</span>
          <span v-if="overlay.tier === 'full'" class="mini-bar" aria-hidden="true">
            <span
              class="mini-bar-fill"
              :style="{ width: `${overlay.island.progress_percent}%` }"
            ></span>
          </span>
          <span v-if="overlay.tier === 'full'" class="island-stat">{{ formatIslandStat(overlay.island) }}</span>
        </button>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onBeforeUnmount, onMounted, shallowRef, watch } from "vue";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import type { IslandTopicDto } from "../../types";
import { createMiniCloudMist } from "../../three/fogCluster";
import {
  buildMiniIslandTerrain,
  MINI_ISLAND_SCALE,
  MINI_ISLAND_Y_OFFSET,
} from "../../three/islandTerrains";
import {
  createContactShadowDisc,
  isWaterDecorAsset,
  loadBuiltInBuilding,
  loadDecorAsset,
  loadPropAsset,
  resolveBuildingModelKey,
} from "../../three/modelLibrary";
import { enhanceDecorWaterMeshes } from "../../three/waterShaders";
import {
  AnimatedObjectRegistry,
  createAdaptiveResolution,
  QUALITY,
} from "../../three/quality";
import {
  addStorybookLighting,
  applyLockedHouseAppearance,
  createBuildingMesh,
  createFloatingLockBadge,
  createOcean,
  createRenderer,
  createSailboat,
  disposeTerrainCustomResources,
  loadCustom3dModel,
  type AnimatedOcean,
} from "../../three/sceneUtils";
import { createSunBloomPipeline, type SunBloomController } from "../../three/sunBloom";

const props = defineProps<{
  islands: IslandTopicDto[];
  paused?: boolean;
}>();

const emit = defineEmits<{
  (e: "select-island", island: IslandTopicDto): void;
  (e: "azimuth-change", radians: number): void;
}>();

type LabelTier = "full" | "compact" | "minimal" | "icon" | "hidden";

interface OverlayPoint {
  island: IslandTopicDto;
  visible: boolean;
  labelX: number;
  labelY: number;
  badgeX: number;
  badgeY: number;
  tier: LabelTier;
}

const canvasHost = shallowRef<HTMLElement | null>(null);
const overlays = shallowRef<OverlayPoint[]>([]);

const ARCHIPELAGO_WATER_LEVEL = -0.26;

let renderer: THREE.WebGLRenderer | null = null;
let scene: THREE.Scene | null = null;
let camera: THREE.PerspectiveCamera | null = null;
let controls: OrbitControls | null = null;
let ocean: AnimatedOcean | null = null;
let sunBloom: SunBloomController | null = null;
let animationFrameId = 0;
let islandsGroup: THREE.Group | null = null;
let disposeLighting: (() => void) | null = null;
let governor: ReturnType<typeof createAdaptiveResolution> | null = null;
let sailboats: { group: THREE.Group; curve: THREE.CatmullRomCurve3; offset: number; speed: number }[] = [];
const islandAnchors = new Map<string, THREE.Vector3>();
const raycaster = new THREE.Raycaster();
const pointer = new THREE.Vector2();
const islandPickMeshes: { mesh: THREE.Object3D; island: IslandTopicDto }[] = [];
let pointerDownPos = { x: 0, y: 0 };

const anim = new AnimatedObjectRegistry();
let frameNo = 0;
let lastAzimuth = NaN;
let lastResizeW = 0;
let lastResizeH = 0;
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
  rebuildIslands();
}

const prevView = new THREE.Matrix4();
const prevProj = new THREE.Matrix4();
let prevW = 0;
let prevH = 0;
let overlaysDirty = true;

const LABEL_OFFSET = new THREE.Vector3(0, -0.05, 3.35);
const BADGE_OFFSET = new THREE.Vector3(0, 2.75, -0.2);
const tmpLabelWorld = new THREE.Vector3();
const tmpBadgeWorld = new THREE.Vector3();
const tmpBoatPos = new THREE.Vector3();
const tmpBoatNextPos = new THREE.Vector3();

function matricesDiffer(a: THREE.Matrix4, b: THREE.Matrix4): boolean {
  const ae = a.elements;
  const be = b.elements;
  for (let i = 0; i < 16; i++) {
    if (Math.abs(ae[i] - be[i]) > 1e-5) return true;
  }
  return false;
}

const DEFAULT_CAMERA_POS = new THREE.Vector3(0, 18.5, 22.0);
const DEFAULT_TARGET = new THREE.Vector3(0, 0.2, 0.2);
const ISLAND_BOAT_CLEARANCE = 4.65;

function formatIslandStat(island: IslandTopicDto): string {
  if (island.total_levels === 0) return "New";
  if (island.progress_percent === 0) return `0% · ${island.total_levels} lvls`;
  return `${island.progress_percent}% (${island.completed_levels}/${island.total_levels})`;
}

function buildMiniIsland(island: IslandTopicDto): THREE.Group {
  const group = buildMiniIslandTerrain(island.biome, ARCHIPELAGO_WATER_LEVEL);
  group.position.set(island.position_x, 0, island.position_z);

  for (const unit of island.units) {
    const lx = unit.position_x * MINI_ISLAND_SCALE;
    const ly = unit.position_y * MINI_ISLAND_SCALE + MINI_ISLAND_Y_OFFSET;
    const lz = unit.position_z * MINI_ISLAND_SCALE;

    const holder = new THREE.Group();
    holder.position.set(lx, ly, lz);
    group.add(holder);

    const disc = createContactShadowDisc(0.54, 0.44);
    holder.add(disc);

    const isLocked = unit.status === "locked";
    const modelKey = resolveBuildingModelKey(unit.building_type, unit.upgrade_level);

    const placeholder = createBuildingMesh(unit.building_type, island.biome);
    placeholder.scale.setScalar(MINI_ISLAND_SCALE);
    if (isLocked) applyLockedHouseAppearance(placeholder);
    holder.add(placeholder);

    void loadBuiltInBuilding(modelKey, 2)
      .then((building) => {
        if (!holder.parent) return;
        if (placeholder.parent) holder.remove(placeholder);
        building.scale.setScalar(MINI_ISLAND_SCALE);
        if (isLocked) applyLockedHouseAppearance(building);
        holder.add(building);
      })
      .catch(() => {
        // Keep the procedural building placeholder on fallback
      });

    const upgradeLift = (unit.upgrade_level || 0) * 0.24;
    if (isLocked) {
      const miniLock = new THREE.Group();
      miniLock.position.set(0, 0.92 + upgradeLift, 0);
      miniLock.userData.isFloatingLockBadge = true;
      miniLock.userData.baseLockY = 0.92 + upgradeLift;
      holder.add(miniLock);
      void loadPropAsset("padlock")
        .then((padlock) => {
          if (!miniLock.parent) return;
          padlock.scale.setScalar(0.5);
          miniLock.add(padlock);
        })
        .catch(() => {
          if (!miniLock.parent) return;
          const fb = createFloatingLockBadge();
          fb.scale.setScalar(0.48);
          miniLock.add(fb);
        });
    } else if (unit.is_foggy) {
      const mist = createMiniCloudMist();
      mist.scale.setScalar(1 + (unit.upgrade_level || 0) * 0.16);
      holder.add(mist);
    }
  }

  for (const st of island.structures ?? []) {
    const sx = st.position_x * MINI_ISLAND_SCALE;
    const sy = st.position_y * MINI_ISLAND_SCALE + MINI_ISLAND_Y_OFFSET;
    const sz = st.position_z * MINI_ISLAND_SCALE;
    const holder = new THREE.Group();
    holder.position.set(sx, sy, sz);
    group.add(holder);
    holder.add(createContactShadowDisc(0.5, 0.4));

    if (st.custom_model_url) {
      const mScale = (st.custom_model_scale ?? 1.0) * MINI_ISLAND_SCALE;
      const mY = (st.custom_model_y_offset ?? 0.0) * MINI_ISLAND_SCALE;
      void loadCustom3dModel(st.custom_model_url, mScale, mY)
        .then((obj) => {
          if (holder.parent) holder.add(obj);
        })
        .catch(() => {});
    } else {
      const stPlaceholder = createBuildingMesh(st.building_type, island.biome);
      stPlaceholder.scale.setScalar(MINI_ISLAND_SCALE);
      holder.add(stPlaceholder);
      void loadBuiltInBuilding(st.building_type, 2)
        .then((obj) => {
          if (!holder.parent) return;
          if (stPlaceholder.parent) holder.remove(stPlaceholder);
          obj.scale.setScalar(MINI_ISLAND_SCALE);
          holder.add(obj);
        })
        .catch(() => {});
    }
  }

  for (const decor of island.decor ?? []) {
    const dx = decor.position_x * MINI_ISLAND_SCALE;
    const dy = decor.position_y * MINI_ISLAND_SCALE + MINI_ISLAND_Y_OFFSET;
    const dz = decor.position_z * MINI_ISLAND_SCALE;

    const dHolder = new THREE.Group();
    dHolder.position.set(dx, dy, dz);
    dHolder.rotation.y = decor.rotation_y;
    group.add(dHolder);

    const isWater = isWaterDecorAsset(decor.asset_type);
    void loadDecorAsset(decor.asset_type, isWater)
      .then((obj) => {
        if (!dHolder.parent) return;
        obj.scale.setScalar(decor.scale * MINI_ISLAND_SCALE);
        if (isWater) {
          enhanceDecorWaterMeshes(obj, island.biome, group);
          anim.invalidate();
        }
        dHolder.add(obj);
      })
      .catch(() => {});
  }

  const hitMesh = new THREE.Mesh(
    new THREE.CylinderGeometry(4.0, 4.0, 2.4, 20),
    new THREE.MeshBasicMaterial({ visible: false }),
  );
  hitMesh.position.y = 0.6;
  group.add(hitMesh);
  islandPickMeshes.push({ mesh: hitMesh, island });

  islandAnchors.set(island.id, new THREE.Vector3(island.position_x, 0, island.position_z));
  return group;
}

function pushPointOutsideIslands(pt: THREE.Vector3, islands: IslandTopicDto[]): void {
  for (let pass = 0; pass < 3; pass++) {
    for (const isl of islands) {
      const dx = pt.x - isl.position_x;
      const dz = pt.z - isl.position_z;
      const dist = Math.hypot(dx, dz);
      if (dist < ISLAND_BOAT_CLEARANCE) {
        if (dist < 0.001) {
          pt.x = isl.position_x + ISLAND_BOAT_CLEARANCE;
        } else {
          const push = (ISLAND_BOAT_CLEARANCE - dist) / dist;
          pt.x += dx * push;
          pt.z += dz * push;
        }
      }
    }
  }
}

function buildRoutesAndBoats(root: THREE.Group, islands: IslandTopicDto[]): void {
  sailboats = [];
  if (islands.length < 2) return;

  const pairs: [number, number][] = [];
  for (let i = 1; i < islands.length; i++) {
    const cur = islands[i];
    if (!cur) continue;
    let bestIdx = 0;
    let bestDist = Infinity;
    for (let j = 0; j < i; j++) {
      const other = islands[j];
      if (!other) continue;
      const dist = Math.hypot(cur.position_x - other.position_x, cur.position_z - other.position_z);
      if (dist < bestDist) {
        bestDist = dist;
        bestIdx = j;
      }
    }
    pairs.push([bestIdx, i]);
  }

  pairs.forEach(([aIdx, bIdx], idx) => {
    const a = islands[aIdx];
    const b = islands[bIdx];
    if (!a || !b) return;

    const centerA = new THREE.Vector3(a.position_x, -0.18, a.position_z);
    const centerB = new THREE.Vector3(b.position_x, -0.18, b.position_z);
    const ab = centerB.clone().sub(centerA);
    const totalDist = Math.max(0.01, Math.hypot(ab.x, ab.z));
    const dir = new THREE.Vector3(ab.x / totalDist, 0, ab.z / totalDist);
    const perp = new THREE.Vector3(-dir.z, 0, dir.x);

    const harborOffset = Math.min(ISLAND_BOAT_CLEARANCE + 0.15, totalDist * 0.35);
    const harborA = centerA.clone().addScaledVector(dir, harborOffset);
    const harborB = centerB.clone().addScaledVector(dir, -harborOffset);
    harborA.y = -0.18;
    harborB.y = -0.18;

    const bowSign = idx % 2 === 0 ? 1 : -1;
    const bowMag = Math.min(2.2, Math.max(1.1, totalDist * 0.14));

    const outboundPoints: THREE.Vector3[] = [];
    const legSteps = 10;
    for (let s = 0; s <= legSteps; s++) {
      const t = s / legSteps;
      const p = harborA.clone().lerp(harborB, t);
      p.addScaledVector(perp, Math.sin(t * Math.PI) * bowMag * bowSign);
      pushPointOutsideIslands(p, islands);
      p.y = -0.18;
      outboundPoints.push(p);
    }

    const routeCurve = new THREE.CatmullRomCurve3(outboundPoints);
    const pts = routeCurve.getPoints(36);
    const lineGeo = new THREE.BufferGeometry().setFromPoints(pts);
    const lineMat = new THREE.LineDashedMaterial({
      color: 0xffffff,
      dashSize: 0.42,
      gapSize: 0.32,
      transparent: true,
      opacity: 0.72,
    });
    const line = new THREE.Line(lineGeo, lineMat);
    line.computeLineDistances();
    root.add(line);

    if (idx < 4) {
      const returnPoints: THREE.Vector3[] = [];
      for (let s = 1; s < legSteps; s++) {
        const t = s / legSteps;
        const p = harborB.clone().lerp(harborA, t);
        p.addScaledVector(perp, Math.sin(t * Math.PI) * bowMag * -bowSign);
        pushPointOutsideIslands(p, islands);
        p.y = -0.18;
        returnPoints.push(p);
      }

      const loopCurve = new THREE.CatmullRomCurve3([...outboundPoints, ...returnPoints], true);
      const boatHolder = new THREE.Group();
      root.add(boatHolder);
      void loadPropAsset("sailboat")
        .then((boat) => {
          if (!boatHolder.parent) return;
          boat.scale.setScalar(1.05);
          boatHolder.add(boat);
        })
        .catch(() => {
          if (!boatHolder.parent) return;
          boatHolder.add(createSailboat());
        });
      sailboats.push({
        group: boatHolder,
        curve: loopCurve,
        offset: (idx * 0.37) % 1,
        speed: 0.03 + idx * 0.005,
      });
    }
  });
}

function rebuildIslands(): void {
  if (!scene || !islandsGroup) return;
  disposeTerrainCustomResources(islandsGroup);
  scene.remove(islandsGroup);
  islandPickMeshes.length = 0;
  islandAnchors.clear();

  islandsGroup = new THREE.Group();
  lastArchFingerprint = archipelagoFingerprint(props.islands);
  for (const island of props.islands) {
    islandsGroup.add(buildMiniIsland(island));
  }
  buildRoutesAndBoats(islandsGroup, props.islands);
  scene.add(islandsGroup);
  anim.invalidate();
  overlaysDirty = true;
  if (renderer && QUALITY.shadowUpdateInterval > 1) {
    renderer.shadowMap.needsUpdate = true;
  }
}

interface ScreenRect {
  left: number;
  right: number;
  top: number;
  bottom: number;
}

function getBaseLabelTier(targetDist: number, isMobile: boolean): LabelTier {
  if (isMobile) {
    if (targetDist < 22) return "full";
    if (targetDist < 38) return "compact";
    return "minimal";
  }
  if (targetDist < 42) return "full";
  if (targetDist < 58) return "compact";
  return "minimal";
}

function estimateLabelSize(
  island: IslandTopicDto,
  tier: LabelTier,
  isMobile: boolean,
): { w: number; h: number } {
  if (tier === "icon") {
    return { w: isMobile ? 30 : 34, h: isMobile ? 26 : 30 };
  }
  if (tier === "minimal") {
    const maxW = isMobile ? 68 : 90;
    const textW = Math.min(island.title.length * (isMobile ? 6.5 : 7.5), maxW);
    return { w: textW + (isMobile ? 38 : 44), h: isMobile ? 24 : 28 };
  }
  if (tier === "compact") {
    const maxW = isMobile ? 96 : 130;
    const textW = Math.min(island.title.length * (isMobile ? 7 : 8), maxW);
    return { w: textW + (isMobile ? 42 : 50), h: isMobile ? 28 : 32 };
  }
  const maxW = isMobile ? 120 : 220;
  const textW = Math.min(island.title.length * (isMobile ? 7.2 : 8.2), maxW);
  const statW = formatIslandStat(island).length * (isMobile ? 6.5 : 7.2);
  const barW = isMobile ? 0 : 52;
  return { w: textW + statW + barW + (isMobile ? 54 : 74), h: isMobile ? 30 : 36 };
}

function makeRect(cx: number, cy: number, w: number, h: number): ScreenRect {
  return { left: cx - w * 0.5, right: cx + w * 0.5, top: cy - h * 0.5, bottom: cy + h * 0.5 };
}

function rectsOverlap(a: ScreenRect, b: ScreenRect, pad = 4): boolean {
  return !(
    a.right + pad < b.left ||
    a.left - pad > b.right ||
    a.bottom + pad < b.top ||
    a.top - pad > b.bottom
  );
}

function updateOverlays(): void {
  if (!camera || !canvasHost.value) return;
  const width = canvasHost.value.clientWidth;
  const height = canvasHost.value.clientHeight;
  if (
    !overlaysDirty &&
    width === prevW &&
    height === prevH &&
    !matricesDiffer(camera.matrixWorld, prevView) &&
    !matricesDiffer(camera.projectionMatrix, prevProj)
  ) {
    return;
  }
  prevW = width;
  prevH = height;
  prevView.copy(camera.matrixWorld);
  prevProj.copy(camera.projectionMatrix);
  overlaysDirty = false;

  const isMobile = width < 640;
  const targetDist = controls ? camera.position.distanceTo(controls.target) : camera.position.length();
  const baseTier = getBaseLabelTier(targetDist, isMobile);

  interface ProjectedCandidate {
    island: IslandTopicDto;
    visible: boolean;
    labelX: number;
    labelY: number;
    badgeX: number;
    badgeY: number;
    camDist: number;
    tier: LabelTier;
  }

  const candidates: ProjectedCandidate[] = [];
  for (const island of props.islands) {
    const anchor = islandAnchors.get(island.id);
    if (!anchor) continue;

    tmpLabelWorld.copy(anchor).add(LABEL_OFFSET).project(camera);
    tmpBadgeWorld.copy(anchor).add(BADGE_OFFSET).project(camera);

    const visible = tmpLabelWorld.z < 1 && tmpLabelWorld.z > -1;
    candidates.push({
      island,
      visible,
      labelX: (tmpLabelWorld.x * 0.5 + 0.5) * width,
      labelY: (-tmpLabelWorld.y * 0.5 + 0.5) * height,
      badgeX: (tmpBadgeWorld.x * 0.5 + 0.5) * width,
      badgeY: (-tmpBadgeWorld.y * 0.5 + 0.5) * height,
      camDist: camera.position.distanceTo(anchor),
      tier: "hidden",
    });
  }

  // Place closest-to-camera labels first so foreground islands keep richer labels
  const byDist = [...candidates].sort((a, b) => a.camDist - b.camDist);
  const placedRects: ScreenRect[] = [];
  const tierFallbacks: LabelTier[] =
    baseTier === "full"
      ? ["full", "compact", "minimal", "icon"]
      : baseTier === "compact"
        ? ["compact", "minimal", "icon"]
        : ["minimal", "icon"];

  for (const c of byDist) {
    if (!c.visible) continue;
    for (const candidateTier of tierFallbacks) {
      const { w, h } = estimateLabelSize(c.island, candidateTier, isMobile);
      const rect = makeRect(c.labelX, c.labelY, w, h);
      if (!placedRects.some((r) => rectsOverlap(rect, r))) {
        c.tier = candidateTier;
        placedRects.push(rect);
        break;
      }
    }
  }

  // Render farthest-to-closest so closer labels stack above farther ones
  overlays.value = byDist.reverse().map((c) => ({
    island: c.island,
    visible: c.visible,
    labelX: c.labelX,
    labelY: c.labelY,
    badgeX: c.badgeX,
    badgeY: c.badgeY,
    tier: c.tier,
  }));
}

function handlePointerDown(ev: PointerEvent): void {
  pointerDownPos = { x: ev.clientX, y: ev.clientY };
}

function handlePointerUp(ev: PointerEvent): void {
  const dx = ev.clientX - pointerDownPos.x;
  const dy = ev.clientY - pointerDownPos.y;
  if (Math.hypot(dx, dy) > 6 || !camera || !canvasHost.value) return;

  const rect = canvasHost.value.getBoundingClientRect();
  pointer.x = ((ev.clientX - rect.left) / rect.width) * 2 - 1;
  pointer.y = -((ev.clientY - rect.top) / rect.height) * 2 + 1;

  raycaster.setFromCamera(pointer, camera);
  const targets = islandPickMeshes.map((item) => item.mesh);
  const hits = raycaster.intersectObjects(targets, false);
  if (hits.length > 0) {
    const hitObj = hits[0].object;
    const match = islandPickMeshes.find((item) => item.mesh === hitObj);
    if (match) {
      emit("select-island", match.island);
    }
  }
}

function handleResize(): void {
  if (!renderer || !camera || !canvasHost.value) return;
  const w = canvasHost.value.clientWidth;
  const h = canvasHost.value.clientHeight;
  if (w === lastResizeW && h === lastResizeH) return;
  lastResizeW = w;
  lastResizeH = h;
  overlaysDirty = true;
  camera.aspect = w / h;
  camera.updateProjectionMatrix();
  renderer.setSize(w, h);
  sunBloom?.setSize(w, h);
}

function zoomStep(factor: number): void {
  if (!camera || !controls) return;
  const offset = camera.position.clone().sub(controls.target);
  offset.multiplyScalar(factor);
  const dist = offset.length();
  if (dist >= controls.minDistance && dist <= controls.maxDistance) {
    camera.position.copy(controls.target).add(offset);
    controls.update();
  }
}

function frameIslandsDefault(): { target: THREE.Vector3; pos: THREE.Vector3 } {
  if (props.islands.length === 0) {
    return { target: DEFAULT_TARGET.clone(), pos: DEFAULT_CAMERA_POS.clone() };
  }
  let minX = Infinity;
  let maxX = -Infinity;
  let minZ = Infinity;
  let maxZ = -Infinity;
  for (const isl of props.islands) {
    minX = Math.min(minX, isl.position_x);
    maxX = Math.max(maxX, isl.position_x);
    minZ = Math.min(minZ, isl.position_z);
    maxZ = Math.max(maxZ, isl.position_z);
  }
  const cx = (minX + maxX) * 0.5;
  const cz = (minZ + maxZ) * 0.5;
  const span = Math.max(12, maxX - minX + 9, maxZ - minZ + 9);
  const dist = Math.min(54, Math.max(20, span * 0.92));
  return {
    target: new THREE.Vector3(cx, 0.2, cz + 0.3),
    pos: new THREE.Vector3(cx, dist * 0.72, cz + dist * 0.86),
  };
}

function resetCamera(): void {
  if (!camera || !controls) return;
  const { target, pos } = frameIslandsDefault();
  camera.position.copy(pos);
  controls.target.copy(target);
  controls.update();
}

defineExpose({
  zoomIn: () => zoomStep(0.82),
  zoomOut: () => zoomStep(1.22),
  resetCamera,
});

onMounted(() => {
  const host = canvasHost.value;
  if (!host) return;

  lastResizeW = host.clientWidth;
  lastResizeH = host.clientHeight;

  scene = new THREE.Scene();
  camera = new THREE.PerspectiveCamera(42, host.clientWidth / host.clientHeight, 0.1, 240);
  const initialFrame = frameIslandsDefault();
  camera.position.copy(initialFrame.pos);

  renderer = createRenderer(host);
  disposeLighting = addStorybookLighting(scene, renderer, 38);
  ocean = createOcean(scene, 280, {
    biome: "archipelago",
    waterLevel: ARCHIPELAGO_WATER_LEVEL,
  });
  sunBloom = createSunBloomPipeline(renderer, scene, camera, host, "archipelago");
  governor = createAdaptiveResolution(renderer, (pr) => sunBloom?.setPixelRatio(pr));

  controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  controls.dampingFactor = 0.07;
  controls.target.copy(initialFrame.target);
  controls.minDistance = 9;
  controls.maxDistance = 75;
  controls.maxPolarAngle = Math.PI / 2.25;
  controls.minPolarAngle = Math.PI / 6;

  islandsGroup = new THREE.Group();
  scene.add(islandsGroup);
  rebuildIslands();

  renderer.domElement.addEventListener("pointerdown", handlePointerDown);
  renderer.domElement.addEventListener("pointerup", handlePointerUp);
  renderer.domElement.addEventListener("webglcontextlost", handleContextLost);
  renderer.domElement.addEventListener("webglcontextrestored", handleContextRestored);
  window.addEventListener("resize", handleResize);

  const clock = new THREE.Clock();
  const animate = (now: number) => {
    animationFrameId = requestAnimationFrame(animate);
    if (props.paused || document.hidden || contextLost) {
      clock.getDelta();
      governor?.reset();
      return;
    }
    governor?.tick(now);

    const elapsed = clock.getElapsedTime();
    ocean?.update(elapsed);
    anim.refresh(islandsGroup, elapsed);
    anim.setTime(elapsed);

    for (const item of sailboats) {
      const t = (item.offset + elapsed * item.speed) % 1;
      item.curve.getPointAt(t, tmpBoatPos);
      item.curve.getPointAt((t + 0.01) % 1, tmpBoatNextPos);
      item.group.position.set(
        tmpBoatPos.x,
        -0.21 + Math.sin(elapsed * 2.4 + item.offset * 6) * 0.04,
        tmpBoatPos.z,
      );
      item.group.lookAt(tmpBoatNextPos.x, item.group.position.y, tmpBoatNextPos.z);
    }

    for (const obj of anim.locks) {
      const baseY = (obj.userData.baseLockY as number) ?? 1.38;
      obj.position.y = baseY + Math.sin(elapsed * 2.2) * 0.05;
    }
    for (const obj of anim.rotors) {
      obj.rotation.z = elapsed * 0.9;
    }
    for (const obj of anim.boats) {
      obj.position.y = -0.21 + Math.sin(elapsed * 2.1) * 0.03;
    }
    for (const obj of anim.floes) {
      const baseY = (obj.userData.baseY as number) ?? -0.23;
      obj.position.y = baseY + Math.sin(elapsed * 1.6) * 0.025;
    }

    controls?.update();
    if (controls) {
      const az = controls.getAzimuthalAngle();
      if (!(Math.abs(az - lastAzimuth) < 0.003)) {
        lastAzimuth = az;
        emit("azimuth-change", az);
      }
    }
    if (renderer && QUALITY.shadowUpdateInterval > 1 && ++frameNo % QUALITY.shadowUpdateInterval === 0) {
      renderer.shadowMap.needsUpdate = true;
    }
    ocean?.renderDepth(renderer!, scene!, camera!);
    if (sunBloom) {
      sunBloom.render();
    } else {
      renderer?.render(scene!, camera!);
    }
    updateOverlays();
  };
  animationFrameId = requestAnimationFrame(animate);
});

function archipelagoFingerprint(list: IslandTopicDto[]): string {
  return JSON.stringify(
    list.map((isl) => [
      isl.id,
      isl.biome,
      isl.position_x,
      isl.position_z,
      isl.units.map((u) => [
        u.id,
        u.building_type,
        u.status,
        u.upgrade_level,
        u.is_foggy,
        u.position_x,
        u.position_y,
        u.position_z,
      ]),
      isl.structures.map((s) => [
        s.id,
        s.building_type,
        s.custom_model_url,
        s.position_x,
        s.position_y,
        s.position_z,
      ]),
      isl.decor.map((d) => [d.id, d.asset_type, d.position_x, d.position_z, d.rotation_y, d.scale]),
    ]),
  );
}

let lastArchFingerprint = "";

watch(
  () => props.islands,
  (nextList) => {
    const fp = archipelagoFingerprint(nextList);
    if (fp === lastArchFingerprint) return;
    lastArchFingerprint = fp;
    rebuildIslands();
  },
  { deep: true },
);

onBeforeUnmount(() => {
  cancelAnimationFrame(animationFrameId);
  disposeTerrainCustomResources(islandsGroup);
  ocean?.dispose();
  ocean = null;
  sunBloom?.dispose();
  sunBloom = null;
  disposeLighting?.();
  window.removeEventListener("resize", handleResize);
  renderer?.domElement.removeEventListener("pointerdown", handlePointerDown);
  renderer?.domElement.removeEventListener("pointerup", handlePointerUp);
  renderer?.domElement.removeEventListener("webglcontextlost", handleContextLost);
  renderer?.domElement.removeEventListener("webglcontextrestored", handleContextRestored);
  controls?.dispose();
  renderer?.dispose();
  renderer?.domElement.remove();
});
</script>

<style scoped>
.scene-shell {
  position: relative;
  width: 100%;
  height: 100%;
}

.canvas-host {
  position: relative;
  overflow: hidden;
  width: 100%;
  height: 100%;
}

.empty-ocean-overlay {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
  pointer-events: none;
  z-index: 10;
}

.empty-card {
  pointer-events: auto;
  width: min(500px, 92vw);
  padding: 28px 30px;
  text-align: center;
}

.empty-emoji {
  font-size: 42px;
  margin-bottom: 8px;
}

.empty-actions {
  display: flex;
  justify-content: center;
  flex-wrap: wrap;
  gap: 10px;
}

.overlay-layer {
  position: absolute;
  inset: 0;
  pointer-events: none;
  overflow: hidden;
}

.island-label {
  position: absolute;
  transform: translate(-50%, -50%);
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 6px 14px;
  font-family: "Fredoka", "Nunito", sans-serif;
  font-size: 15px;
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
  transition: transform 0.14s ease, box-shadow 0.14s ease;
}

.island-label:hover {
  transform: translate(-50%, -50%) scale(1.05);
}

.island-name {
  max-width: 220px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.island-label.tier-compact {
  gap: 6px;
  padding: 4px 10px;
  font-size: 13px;
}

.island-label.tier-compact .island-name {
  max-width: 130px;
}

.island-label.tier-minimal {
  gap: 5px;
  padding: 3px 8px;
  font-size: 12px;
}

.island-label.tier-minimal .island-name {
  max-width: 90px;
}

.island-label.tier-icon {
  gap: 0;
  padding: 4px 7px;
  font-size: 14px;
  line-height: 1;
}

.mini-bar {
  width: 44px;
  height: 7px;
  border-radius: 999px;
  background: var(--bs-border);
  overflow: hidden;
  display: inline-block;
}

.mini-bar-fill {
  display: block;
  height: 100%;
  border-radius: 999px;
  background: linear-gradient(90deg, var(--bs-emerald), var(--bs-emerald-deep));
  transition: width 0.25s ease;
}

.island-stat {
  font-size: 13px;
  color: var(--bs-ink-muted);
}

.cloud-badge {
  position: absolute;
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 5px 12px;
  border-radius: 999px;
  border: 2px solid var(--bs-purple-border);
  background: var(--bs-purple-soft);
  color: var(--bs-purple-deep);
  font-family: "Fredoka", "Nunito", sans-serif;
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  animation: floatBob 2.6s ease-in-out infinite, pulseGlow 2.6s ease-in-out infinite;
}

.cloud-badge.is-compact {
  gap: 3px;
  padding: 3px 8px;
  font-size: 11px;
}

.cloud-sub {
  font-size: 11px;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  opacity: 0.85;
}

@media (max-width: 640px) {
  .island-label {
    gap: 5px;
    padding: 4px 10px;
    font-size: 12px;
  }

  .island-name {
    max-width: 120px;
  }

  .mini-bar {
    display: none;
  }

  .island-stat {
    font-size: 11px;
  }

  .island-label.tier-compact {
    gap: 4px;
    padding: 3px 8px;
    font-size: 11.5px;
  }

  .island-label.tier-compact .island-name {
    max-width: 96px;
  }

  .island-label.tier-minimal {
    gap: 3px;
    padding: 2px 7px;
    font-size: 11px;
  }

  .island-label.tier-minimal .island-name {
    max-width: 68px;
  }

  .island-label.tier-icon {
    padding: 3px 6px;
    font-size: 13px;
  }

  .cloud-badge {
    gap: 3px;
    padding: 3px 8px;
    font-size: 11px;
  }

  .cloud-sub {
    display: none;
  }
}
</style>
