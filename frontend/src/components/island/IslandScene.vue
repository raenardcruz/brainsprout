<template>
  <div class="scene-shell" :class="{ 'placing-cursor': Boolean(placementDraft) && !pinnedSpot }">
    <div ref="canvasHost" class="canvas-host"></div>

    <div class="overlay-layer" :class="{ 'placement-dimmed': Boolean(placementDraft) }">
      <!-- Unit Buildings Overlays -->
      <template v-for="item in unitOverlays" :key="item.unit.id">
        <button
          v-if="item.visible && item.showTopBadge && item.unit.status === 'locked'"
          class="lock-float-badge"
          :style="{ left: `${item.topX}px`, top: `${item.topY}px`, zIndex: item.zIndex }"
          @click="$emit('locked-unit-click', item.unit)"
          title="Locked — complete the previous unit first"
        >
          <span>🔒</span>
        </button>

        <div
          v-else-if="item.visible && item.tier !== 'hidden' && item.unit.is_foggy && !clearingUnitIds.has(item.unit.id)"
          class="fog-actions-float"
          :class="{ 'is-compact': item.tier !== 'full' }"
          :style="{ left: `${item.topX}px`, top: `${item.topY}px`, zIndex: item.zIndex }"
        >
          <button class="clear-fog-pill" @click="$emit('open-review', item.unit)">
            <span>☁️</span>
            <span>{{ item.tier === 'full' ? 'Clear Fog' : 'Fog' }}</span>
          </button>
          <button
            v-if="item.tier === 'full' && island.island_shields > 0"
            class="shield-fog-pill"
            @click="$emit('clear-fog-shield', item.unit)"
            title="Pause Fog across this island for 48 hours (busy day / vacation freeze) — your recall quiz waits for you!"
          >
            <span>🛡️</span>
            <span>Pause Fog (48h)</span>
          </button>
        </div>

        <button
          v-if="item.visible && item.tier !== 'hidden'"
          class="storybook-pill building-pill"
          :class="[
            `tier-${item.tier}`,
            {
              locked: item.unit.status === 'locked',
              foggy: item.unit.is_foggy && !clearingUnitIds.has(item.unit.id),
              ready: item.unit.status === 'ready',
            },
          ]"
          :style="{ left: `${item.bottomX}px`, top: `${item.bottomY}px`, zIndex: item.zIndex }"
          :title="item.unit.title"
          @click="handleUnitPillClick(item.unit)"
        >
          <span v-if="item.tier === 'icon'" class="pill-icon-only">{{ unitTierIcon(item.unit) }}</span>
          <template v-else-if="item.tier !== 'full'">
            <span class="pill-title">
              <template v-if="item.unit.status === 'locked'">🔒 </template>
              <template v-else-if="item.unit.is_foggy && !clearingUnitIds.has(item.unit.id)">☁️ </template>
              <template v-else-if="item.unit.mastery_level > 0">★ </template>{{ item.unit.title }}
            </span>
          </template>
          <template v-else-if="item.unit.status === 'locked'">
            <span class="pill-title">🔒 {{ item.unit.title }}</span>
            <span class="pill-locked-sub">Complete previous unit to unlock</span>
          </template>
          <template v-else-if="item.unit.is_foggy && !clearingUnitIds.has(item.unit.id)">
            <span class="pill-title">{{ item.unit.title }}</span>
            <span class="pill-fog-sub">Fog of Forgetting</span>
          </template>
          <template v-else-if="item.unit.status === 'ready'">
            <span class="pill-title">{{ item.unit.title }}</span>
            <span class="pill-sub">
              {{ item.unit.levels_completed }}/{{ item.unit.levels_total }} Levels
              <span class="dot-strip">
                <span
                  v-for="lv in item.unit.levels"
                  :key="lv.id"
                  class="lvl-dot"
                  :class="{ done: lv.completed, open: lv.unlocked && !lv.completed }"
                ></span>
              </span>
            </span>
          </template>
          <template v-else>
            <span class="pill-title">
              {{ item.unit.title }}
              <span v-if="item.unit.upgrade_level > 0" class="pill-lvl-tag">
                Lv.{{ item.unit.upgrade_level }}
              </span>
            </span>
            <span v-if="item.unit.mastery_level > 0" class="pill-stars">
              {{ "★".repeat(item.unit.mastery_level) }} · {{ item.unit.levels_completed }}/{{ item.unit.levels_total }}
            </span>
          </template>
        </button>
      </template>

      <!-- Decorative Landmarks Overlays -->
      <template v-for="item in structureOverlays" :key="item.structure.id">
        <button
          v-if="item.visible && item.tier !== 'hidden'"
          class="storybook-pill building-pill"
          :class="`tier-${item.tier}`"
          :style="{ left: `${item.bottomX}px`, top: `${item.bottomY}px`, zIndex: item.zIndex }"
          :title="item.structure.title"
          @click="$emit('open-structure', item.structure)"
        >
          <span v-if="item.tier === 'icon'" class="pill-icon-only">🏛️</span>
          <template v-else>
            <span class="pill-title">🏛️ {{ item.structure.title }}</span>
            <span v-if="item.tier === 'full'" class="pill-deco-sub">Landmark</span>
          </template>
        </button>
      </template>
    </div>

    <!-- Selected Free Nature / Prop Action Bar -->
    <div v-if="selectedDecor && !placementDraft" class="card-chunky decor-action-hud">
      <div class="decor-hud-info">
        <span class="decor-hud-title">
          {{ formatDecorIcon(selectedDecor.asset_type) }} {{ formatDecorTitle(selectedDecor.asset_type) }}
        </span>
        <span class="decor-hud-sub">Free Island Object</span>
      </div>
      <div class="decor-hud-actions">
        <button type="button" class="btn-3d btn-white small" @click="handleMoveSelectedDecor">
          📍 Move
        </button>
        <button type="button" class="btn-3d btn-white small" @click="handleRotateSelectedDecor">
          ↻ Rotate 45°
        </button>
        <div class="scale-stepper" title="Adjust size">
          <button
            type="button"
            class="btn-3d btn-white small step-btn"
            :disabled="selectedDecor.scale <= 0.51"
            @click="handleScaleSelectedDecor(-0.15)"
          >
            −
          </button>
          <span class="scale-readout">{{ selectedDecor.scale.toFixed(2) }}×</span>
          <button
            type="button"
            class="btn-3d btn-white small step-btn"
            :disabled="selectedDecor.scale >= 1.99"
            @click="handleScaleSelectedDecor(0.15)"
          >
            +
          </button>
        </div>
        <button type="button" class="btn-3d btn-red small" @click="handleDeleteSelectedDecor">
          🗑️ Remove
        </button>
        <button type="button" class="close-decor-btn" @click="selectedDecorId = null" title="Close">
          ✕
        </button>
      </div>
    </div>

    <!-- Interactive 3D Placement HUD -->
    <div v-if="placementDraft" class="card-chunky placement-hud">
      <div class="placement-top">
        <div class="placement-title-block">
          <span class="placement-title">{{ placementHeaderTitle }}</span>
          <span v-if="placementDraft.mode === 'create-structure'" class="placement-cost-pill">
            🪵 {{ placementDraft.wood_cost }} · 🪨 {{ placementDraft.stone_cost }}
          </span>
          <span v-else-if="placementDraft.mode === 'create-decor'" class="placement-cost-pill free">
            ✨ FREE
          </span>
        </div>

        <div
          class="placement-status"
          :class="{
            warn: Boolean(statusReason),
            ready: Boolean(pinnedSpot) && !statusReason,
          }"
        >
          <template v-if="statusReason">⚠️ {{ statusReason }}</template>
          <template v-else-if="pinnedSpot">
            Spot pinned! Orbit to inspect, click elsewhere to adjust, or confirm.
          </template>
          <template v-else>
            Click any green spot on the island to place
            <template v-if="isDecorPlacement"> · R rotate · [ ] size · G grid</template>
          </template>
        </div>
      </div>

      <div class="placement-actions">
        <button
          v-if="placementDraft.mode === 'create-structure' || placementDraft.mode === 'create-decor'"
          type="button"
          class="btn-3d btn-white small"
          :disabled="placingBusy"
          @click="$emit('back-to-catalog')"
        >
          ← Catalogue
        </button>

        <button
          v-if="isDecorPlacement"
          type="button"
          class="btn-3d btn-white small"
          :disabled="placingBusy"
          @click="rotateGhostDecor"
          title="Rotate (R)"
        >
          ↻ {{ rotationDegrees }}°
        </button>

        <div v-if="isDecorPlacement" class="scale-stepper" title="Adjust size ([ / ])">
          <button
            type="button"
            class="btn-3d btn-white small step-btn"
            :disabled="placingBusy || activeScale <= 0.51"
            @click="stepGhostScale(-0.15)"
          >
            −
          </button>
          <span class="scale-readout">{{ activeScale.toFixed(2) }}×</span>
          <button
            type="button"
            class="btn-3d btn-white small step-btn"
            :disabled="placingBusy || activeScale >= 1.99"
            @click="stepGhostScale(0.15)"
          >
            +
          </button>
        </div>

        <button
          v-if="isDecorPlacement"
          type="button"
          class="btn-3d btn-white small toggle-chip"
          :class="{ active: snapToGrid }"
          :disabled="placingBusy"
          @click="toggleGridSnap"
          title="Snap to 1.2m modular grid & 90° angles (G)"
        >
          ⊞ Grid
        </button>

        <button
          v-if="placementDraft.mode === 'create-decor'"
          type="button"
          class="btn-3d btn-white small toggle-chip"
          :class="{ active: keepPlacing }"
          :disabled="placingBusy"
          @click="keepPlacing = !keepPlacing"
          title="Stay in placement mode after confirming"
        >
          ♾️ Chain
        </button>

        <button
          v-if="pinnedSpot"
          type="button"
          class="btn-3d btn-white small"
          :disabled="placingBusy"
          @click="repickSpot"
        >
          Repick
        </button>

        <button
          type="button"
          class="btn-3d btn-white small"
          :disabled="placingBusy"
          @click="handleCancelPlacement"
        >
          ✕ Cancel
        </button>

        <button
          type="button"
          class="btn-3d btn-green small"
          :disabled="!pinnedSpot || placingBusy"
          @click="handleConfirmPlacement"
        >
          {{
            placingBusy
              ? "Saving..."
              : placementDraft.mode === "create-structure" || placementDraft.mode === "create-decor"
                ? "✅ Confirm Placement"
                : "✅ Move Here"
          }}
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { useAudioStore } from "../../stores/audio";
import type {
  IslandDecorItem,
  IslandStructureDto,
  IslandTopicDto,
  IslandUnitDto,
  PlacementModeDraft,
} from "../../types";
import { FogClusterController } from "../../three/fogCluster";
import { buildIslandTerrain } from "../../three/islandTerrains";
import {
  createContactShadowDisc,
  DECOR_CATALOG,
  isModularTileAsset,
  isRoadAsset,
  isStairsAsset,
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
  createActiveUnitRing,
  createBuildingMesh,
  createFloatingLockBadge,
  createOcean,
  createRenderer,
  disposeTerrainCustomResources,
  loadCustom3dModel,
  type AnimatedOcean,
} from "../../three/sceneUtils";
import { createSunBloomPipeline, type SunBloomController } from "../../three/sunBloom";

const props = defineProps<{
  island: IslandTopicDto;
  placementDraft?: PlacementModeDraft | null;
  placingBusy?: boolean;
  paused?: boolean;
}>();

const emit = defineEmits<{
  (e: "open-review", unit: IslandUnitDto): void;
  (e: "clear-fog-shield", unit: IslandUnitDto): void;
  (e: "open-unit", unit: IslandUnitDto): void;
  (e: "open-structure", structure: IslandStructureDto): void;
  (e: "locked-unit-click", unit: IslandUnitDto): void;
  (e: "azimuth-change", radians: number): void;
  (
    e: "confirm-placement",
    pos: {
      x: number;
      y: number;
      z: number;
      rotation_y?: number;
      scale?: number;
      keepPlacing?: boolean;
    },
  ): void;
  (e: "cancel-placement"): void;
  (e: "back-to-catalog"): void;
  (e: "start-move-decor", decor: IslandDecorItem): void;
  (e: "rotate-decor", decor: IslandDecorItem): void;
  (e: "scale-decor", decor: IslandDecorItem, scale: number): void;
  (e: "delete-decor", decor: IslandDecorItem): void;
}>();

const audio = useAudioStore();

type LabelTier = "full" | "compact" | "minimal" | "icon" | "hidden";

interface UnitOverlay {
  unit: IslandUnitDto;
  visible: boolean;
  showTopBadge: boolean;
  topX: number;
  topY: number;
  bottomX: number;
  bottomY: number;
  tier: LabelTier;
  zIndex: number;
}

interface StructureOverlay {
  structure: IslandStructureDto;
  visible: boolean;
  bottomX: number;
  bottomY: number;
  tier: LabelTier;
  zIndex: number;
}

type RaycastPlacementResult =
  | { onTerrain: false; valid: false; reason: string }
  | { onTerrain: true; valid: boolean; x: number; y: number; z: number; reason: string | null };

const canvasHost = shallowRef<HTMLElement | null>(null);
const unitOverlays = shallowRef<UnitOverlay[]>([]);
const structureOverlays = shallowRef<StructureOverlay[]>([]);
const clearingUnitIds = ref<Set<string>>(new Set());
const selectedDecorId = ref<string | null>(null);

const pinnedSpot = ref<{ x: number; y: number; z: number } | null>(null);
const hoverValid = ref(false);
const statusReason = ref<string | null>(null);
const activeRotationY = ref(0);
const activeScale = ref(1.0);
const snapToGrid = ref(false);
const keepPlacing = ref(false);

const selectedDecor = computed<IslandDecorItem | null>(() => {
  if (!selectedDecorId.value) return null;
  return (props.island.decor ?? []).find((d) => d.id === selectedDecorId.value) ?? null;
});

const isDecorPlacement = computed(
  () => props.placementDraft?.mode === "create-decor" || props.placementDraft?.mode === "move-decor",
);

const rotationDegrees = computed(() =>
  Math.round(((activeRotationY.value * 180) / Math.PI) % 360),
);

const placementHeaderTitle = computed(() => {
  const d = props.placementDraft;
  if (!d) return "";
  if (d.mode === "create-structure") return `📍 Placing "${d.title}"`;
  if (d.mode === "move-unit") return `📍 Moving "${d.unit.title}"`;
  if (d.mode === "move-structure") return `📍 Moving "${d.structure.title}"`;
  if (d.mode === "create-decor") {
    return `${formatDecorIcon(d.asset_type)} Placing "${d.title}"`;
  }
  return `📍 Moving "${d.title}"`;
});

function formatDecorTitle(assetType: string): string {
  const found = DECOR_CATALOG.find((item) => item.asset_type === assetType);
  return found ? found.name : assetType.replace(/_/g, " ");
}

function formatDecorIcon(assetType: string): string {
  const found = DECOR_CATALOG.find((item) => item.asset_type === assetType);
  return found ? found.icon : "🌿";
}

let renderer: THREE.WebGLRenderer | null = null;
let scene: THREE.Scene | null = null;
let camera: THREE.PerspectiveCamera | null = null;
let controls: OrbitControls | null = null;
let ocean: AnimatedOcean | null = null;
let sunBloom: SunBloomController | null = null;
let animationFrameId = 0;
let islandRoot: THREE.Group | null = null;
let disposeLighting: (() => void) | null = null;
let governor: ReturnType<typeof createAdaptiveResolution> | null = null;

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
  syncIslandScene();
}

const prevView = new THREE.Matrix4();
const prevProj = new THREE.Matrix4();
let prevW = 0;
let prevH = 0;
let overlaysDirty = true;

const tmpTopWorld = new THREE.Vector3();
const tmpBottomWorld = new THREE.Vector3();

function matricesDiffer(a: THREE.Matrix4, b: THREE.Matrix4): boolean {
  const ae = a.elements;
  const be = b.elements;
  for (let i = 0; i < 16; i++) {
    if (Math.abs(ae[i] - be[i]) > 1e-5) return true;
  }
  return false;
}

const ISLAND_WATER_LEVEL = -0.36;

const fogControllers = new Map<string, FogClusterController>();
const unitAnchors = new Map<string, THREE.Vector3>();
const structureAnchors = new Map<string, THREE.Vector3>();
const unitObjects = new Map<string, THREE.Object3D>();
const pickTargets: { mesh: THREE.Object3D; unit?: IslandUnitDto; structure?: IslandStructureDto }[] = [];
const decorPickTargets: { mesh: THREE.Object3D; decor: IslandDecorItem }[] = [];
const upgradeBursts: {
  group: THREE.Group;
  particles: { mesh: THREE.Mesh; vel: THREE.Vector3; life: number; maxLife: number }[];
  targetObj?: THREE.Object3D;
  elapsed: number;
}[] = [];
const raycaster = new THREE.Raycaster();
const pointer = new THREE.Vector2();
let pointerDownPos = { x: 0, y: 0 };

let placementGroup: THREE.Group | null = null;
let ghostHolder: THREE.Group | null = null;
let ghostModelGroup: THREE.Group | null = null;
let occupiedRingsGroup: THREE.Group | null = null;
let footprintRingMat: THREE.MeshBasicMaterial | null = null;
let footprintFillMat: THREE.MeshBasicMaterial | null = null;
let ghostLoadToken = 0;
let ghostState: "valid" | "pinned" | "invalid" = "valid";

const DEFAULT_CAMERA_POS = new THREE.Vector3(0.5, 10.6, 13.8);
const DEFAULT_TARGET = new THREE.Vector3(0, 0.4, -0.3);

function handleUnitPillClick(unit: IslandUnitDto): void {
  if (props.placementDraft) return;
  if (unit.status === "locked") {
    emit("locked-unit-click", unit);
    return;
  }
  if (unit.is_foggy && !clearingUnitIds.value.has(unit.id)) {
    emit("open-review", unit);
  } else {
    emit("open-unit", unit);
  }
}

function disposeRemainingFog(): void {
  for (const [id, ctrl] of fogControllers.entries()) {
    if (!clearingUnitIds.value.has(id)) {
      ctrl.dispose();
      fogControllers.delete(id);
    }
  }
}

function applyDimmedAppearance(root: THREE.Object3D, dimmed: boolean): void {
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      if (obj.userData.isContactShadow) return;
      const mats = Array.isArray(obj.material) ? obj.material : [obj.material];
      if (dimmed) {
        if (!obj.userData.dimMaterialCloned) {
          const cloned = mats.map((m) => (m && typeof m.clone === "function" ? m.clone() : m));
          obj.material = Array.isArray(obj.material) ? cloned : cloned[0];
          obj.userData.dimMaterialCloned = true;
        }
        const activeMats = Array.isArray(obj.material) ? obj.material : [obj.material];
        for (const m of activeMats) {
          if (m instanceof THREE.MeshStandardMaterial) {
            if (m.userData.preDimTransparent === undefined) {
              m.userData.preDimTransparent = m.transparent;
              m.userData.preDimOpacity = m.opacity;
            }
            m.transparent = true;
            m.opacity = 0.34;
          }
        }
      } else {
        for (const m of mats) {
          if (m instanceof THREE.MeshStandardMaterial && m.userData.preDimTransparent !== undefined) {
            m.transparent = Boolean(m.userData.preDimTransparent);
            m.opacity = (m.userData.preDimOpacity as number) ?? 1;
            delete m.userData.preDimTransparent;
            delete m.userData.preDimOpacity;
          }
        }
      }
    }
  });
}

function attachBuiltInModel(
  buildingContainer: THREE.Group,
  buildingType: string,
  upgradeLevel: number,
  fogCtrl: FogClusterController | null,
  isFoggy: boolean,
  fogIntensity: number,
  isLocked: boolean,
  isBeingMoved: boolean,
): void {
  const contactDisc = createContactShadowDisc(1.12, 0.4);
  contactDisc.userData.isContactShadow = true;
  buildingContainer.add(contactDisc);

  const placeholder = createBuildingMesh(buildingType, props.island.biome);
  if (isLocked) applyLockedHouseAppearance(placeholder);
  if (isBeingMoved) applyDimmedAppearance(placeholder, true);
  buildingContainer.add(placeholder);

  const modelKey = resolveBuildingModelKey(buildingType, upgradeLevel);
  void loadBuiltInBuilding(modelKey, 1)
    .then((loaded) => {
      if (!buildingContainer.parent) return;
      if (placeholder.parent) buildingContainer.remove(placeholder);
      if (isLocked) applyLockedHouseAppearance(loaded);
      if (isBeingMoved) applyDimmedAppearance(loaded, true);
      buildingContainer.add(loaded);
      if (fogCtrl && isFoggy && !fogCtrl.isClearing()) {
        fogCtrl.setIntensity(fogIntensity);
      }
    })
    .catch(() => {
      // Keep procedural placeholder if GLB fails to load
    });
}

function attachStructureModel(
  container: THREE.Group,
  st: IslandStructureDto,
  isBeingMoved: boolean,
): void {
  const contactDisc = createContactShadowDisc(1.12, 0.4);
  contactDisc.userData.isContactShadow = true;
  container.add(contactDisc);

  const placeholder = createBuildingMesh(st.building_type, props.island.biome);
  if (isBeingMoved) applyDimmedAppearance(placeholder, true);
  container.add(placeholder);

  if (st.custom_model_url) {
    const plinth = new THREE.Mesh(
      new THREE.CylinderGeometry(0.92, 1.02, 0.14, 24),
      new THREE.MeshStandardMaterial({ color: 0xa59e92, roughness: 0.9 }),
    );
    plinth.position.y = 0.07;
    plinth.receiveShadow = true;
    plinth.castShadow = true;
    container.add(plinth);

    void loadCustom3dModel(
      st.custom_model_url,
      st.custom_model_scale ?? 1.0,
      (st.custom_model_y_offset ?? 0.0) + 0.14,
    )
      .then((loaded) => {
        if (!container.parent) return;
        if (placeholder.parent) container.remove(placeholder);
        if (isBeingMoved) applyDimmedAppearance(loaded, true);
        container.add(loaded);
      })
      .catch(() => {
        // Keep procedural placeholder on failure
      });
  } else {
    void loadBuiltInBuilding(st.building_type, 1)
      .then((loaded) => {
        if (!container.parent) return;
        if (placeholder.parent) container.remove(placeholder);
        if (isBeingMoved) applyDimmedAppearance(loaded, true);
        container.add(loaded);
      })
      .catch(() => {
        // Keep procedural placeholder on failure
      });
  }
}

function syncIslandScene(): void {
  if (!scene) return;

  const activeClearing = new Map<string, FogClusterController>();
  for (const [id, ctrl] of fogControllers.entries()) {
    if (ctrl.isClearing()) {
      activeClearing.set(id, ctrl);
    } else {
      ctrl.dispose();
    }
  }
  fogControllers.clear();

  if (islandRoot) {
    disposeTerrainCustomResources(islandRoot);
    scene.remove(islandRoot);
  }
  pickTargets.length = 0;
  decorPickTargets.length = 0;
  unitAnchors.clear();
  structureAnchors.clear();
  unitObjects.clear();

  ocean?.setBiome(props.island.biome);
  sunBloom?.setBiome(props.island.biome);
  islandRoot = buildIslandTerrain(props.island.biome, ISLAND_WATER_LEVEL);

  const movedUnitId =
    props.placementDraft?.mode === "move-unit" ? props.placementDraft.unit.id : null;
  const movedStructureId =
    props.placementDraft?.mode === "move-structure" ? props.placementDraft.structure.id : null;
  const movedDecorId =
    props.placementDraft?.mode === "move-decor" ? props.placementDraft.decor.id : null;

  for (const unit of props.island.units) {
    const anchor = new THREE.Vector3(unit.position_x, unit.position_y, unit.position_z);
    unitAnchors.set(unit.id, anchor);

    const holder = new THREE.Group();
    holder.position.copy(anchor);

    const buildingContainer = new THREE.Group();
    holder.add(buildingContainer);
    unitObjects.set(unit.id, buildingContainer);

    const isLocked = unit.status === "locked";
    const isBeingMoved = movedUnitId === unit.id;
    const upgradeLift = (unit.upgrade_level || 0) * 0.55;
    const fogHeightScale = 1.0 + (unit.upgrade_level || 0) * 0.25;

    let fogCtrl: FogClusterController | null = null;
    if (unit.status === "built") {
      if (activeClearing.has(unit.id)) {
        fogCtrl = activeClearing.get(unit.id)!;
        holder.add(fogCtrl.group);
        fogControllers.set(unit.id, fogCtrl);
      } else if (unit.is_foggy) {
        fogCtrl = new FogClusterController(buildingContainer, unit.fog_intensity, fogHeightScale);
        holder.add(fogCtrl.group);
        fogControllers.set(unit.id, fogCtrl);
      }
    }

    attachBuiltInModel(
      buildingContainer,
      unit.building_type,
      unit.upgrade_level,
      fogCtrl,
      unit.is_foggy,
      unit.fog_intensity,
      isLocked,
      isBeingMoved,
    );
    if (isBeingMoved) {
      applyDimmedAppearance(buildingContainer, true);
    }

    if (unit.status === "ready") {
      const ring = createActiveUnitRing();
      holder.add(ring);
    } else if (isLocked) {
      const lockBadge = new THREE.Group();
      lockBadge.position.set(0, 2.0 + upgradeLift, 0);
      lockBadge.userData.isFloatingLockBadge = true;
      lockBadge.userData.baseLockY = 2.0 + upgradeLift;
      holder.add(lockBadge);
      void loadPropAsset("padlock")
        .then((padlock) => {
          if (!lockBadge.parent) return;
          padlock.scale.setScalar(1.05);
          lockBadge.add(padlock);
        })
        .catch(() => {
          if (!lockBadge.parent) return;
          lockBadge.add(createFloatingLockBadge());
        });
    }

    const hitBox = new THREE.Mesh(
      new THREE.CylinderGeometry(1.15, 1.15, 1.9 + upgradeLift, 12),
      new THREE.MeshBasicMaterial({ visible: false }),
    );
    hitBox.position.y = (1.9 + upgradeLift) * 0.5;
    holder.add(hitBox);
    pickTargets.push({ mesh: hitBox, unit });

    islandRoot.add(holder);
  }

  for (const st of props.island.structures ?? []) {
    const anchor = new THREE.Vector3(st.position_x, st.position_y, st.position_z);
    structureAnchors.set(st.id, anchor);

    const holder = new THREE.Group();
    holder.position.copy(anchor);
    const container = new THREE.Group();
    holder.add(container);

    const isBeingMoved = movedStructureId === st.id;
    attachStructureModel(container, st, isBeingMoved);
    if (isBeingMoved) applyDimmedAppearance(container, true);

    const hitBox = new THREE.Mesh(
      new THREE.CylinderGeometry(1.15, 1.15, 1.9, 12),
      new THREE.MeshBasicMaterial({ visible: false }),
    );
    hitBox.position.y = 0.95;
    holder.add(hitBox);
    pickTargets.push({ mesh: hitBox, structure: st });

    islandRoot.add(holder);
  }

  for (const decor of props.island.decor ?? []) {
    const isMoving = movedDecorId === decor.id;
    const dHolder = new THREE.Group();
    dHolder.position.set(decor.position_x, decor.position_y, decor.position_z);
    dHolder.rotation.y = decor.rotation_y;

    const isRoad = isRoadAsset(decor.asset_type);
    const isWater = isWaterDecorAsset(decor.asset_type);
    const isStairs = isStairsAsset(decor.asset_type);

    if ((!isRoad && !isWater) || decor.asset_type === "water_waterfall_pool") {
      const shadowRad = decor.asset_type.startsWith("tree_")
        ? 0.54 * decor.scale
        : decor.asset_type === "water_waterfall_pool"
          ? 0.55 * decor.scale
          : isStairs
            ? 0.48 * decor.scale
            : 0.34 * decor.scale;
      const baseOpacity =
        decor.asset_type === "water_waterfall_pool"
          ? 0.25
          : isStairs
            ? 0.28
            : 0.42;
      const disc = createContactShadowDisc(shadowRad, isMoving ? 0.16 : baseOpacity);
      disc.userData.isContactShadow = true;
      dHolder.add(disc);
    }

    if (selectedDecorId.value === decor.id && !props.placementDraft) {
      const ringInner =
        decor.asset_type === "water_lake"
          ? 1.15 * decor.scale
          : decor.asset_type === "road_plaza" ||
              decor.asset_type === "water_pond" ||
              decor.asset_type === "water_waterfall_pool"
            ? 0.95 * decor.scale
            : isRoad || isWater || isStairs
              ? 0.62 * decor.scale
              : 0.55 * decor.scale;
      const selRing = new THREE.Mesh(
        new THREE.RingGeometry(ringInner, ringInner + 0.17, 32),
        new THREE.MeshBasicMaterial({
          color: 0xf6c445,
          transparent: true,
          opacity: 0.85,
          side: THREE.DoubleSide,
          depthWrite: false,
        }),
      );
      selRing.rotation.x = -Math.PI / 2;
      selRing.position.y = 0.03;
      dHolder.add(selRing);
    }

    void loadDecorAsset(decor.asset_type, isWater)
      .then((obj) => {
        if (!dHolder.parent) return;
        obj.scale.setScalar(decor.scale);
        if (isMoving) {
          applyDimmedAppearance(obj, true);
        } else if (isWater && islandRoot) {
          enhanceDecorWaterMeshes(obj, props.island.biome, islandRoot);
          anim.invalidate();
        }
        dHolder.add(obj);
      })
      .catch(() => {});

    let hitRadius = 0.65;
    let hitHeight = 1.4;
    let hitY = 0.65;
    if (decor.asset_type === "water_lake") {
      hitRadius = 1.15 * decor.scale;
      hitHeight = 0.24;
      hitY = 0.12;
    } else if (decor.asset_type === "water_waterfall_pool") {
      hitRadius = 0.95 * decor.scale;
      hitHeight = 0.9 * decor.scale;
      hitY = 0.45 * decor.scale;
    } else if (decor.asset_type === "road_plaza" || decor.asset_type === "water_pond") {
      hitRadius = 0.95 * decor.scale;
      hitHeight = 0.24;
      hitY = 0.12;
    } else if (isRoad || isWater) {
      hitRadius = 0.58 * decor.scale;
      hitHeight = 0.24;
      hitY = 0.12;
    } else if (isStairs) {
      hitRadius = 0.68 * decor.scale;
      hitHeight = 1.0 * decor.scale;
      hitY = 0.5 * decor.scale;
    }

    const dHit = new THREE.Mesh(
      new THREE.CylinderGeometry(hitRadius, hitRadius, hitHeight, 12),
      new THREE.MeshBasicMaterial({ visible: false }),
    );
    dHit.position.y = hitY;
    dHolder.add(dHit);
    decorPickTargets.push({ mesh: dHit, decor });

    islandRoot.add(dHolder);
  }

  scene.add(islandRoot);
  anim.invalidate();
  overlaysDirty = true;
  if (renderer && QUALITY.shadowUpdateInterval > 1) {
    renderer.shadowMap.needsUpdate = true;
  }
}

// --- Placement Mode Helpers ---

function disposeGhostResources(root: THREE.Object3D): void {
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      if (Array.isArray(obj.material)) {
        obj.material.forEach((m) => m.dispose());
      } else if (obj.material) {
        obj.material.dispose();
      }
      if (obj.userData.isLocalPlacementGeo) {
        obj.geometry?.dispose();
      }
    }
  });
}

function prepareGhostMaterials(root: THREE.Object3D): void {
  root.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      obj.castShadow = false;
      obj.receiveShadow = false;
      const mats = Array.isArray(obj.material) ? obj.material : [obj.material];
      const cloned = mats.map((m) => {
        const cm = m.clone();
        if (cm instanceof THREE.MeshStandardMaterial) {
          cm.userData.baseGhostColor = cm.color.clone();
          cm.userData.baseGhostEmissive = cm.emissive.clone();
          cm.transparent = true;
          cm.opacity = 0.78;
        }
        return cm;
      });
      obj.material = Array.isArray(obj.material) ? cloned : cloned[0];
    }
  });
}

function setGhostVisualState(state: "valid" | "pinned" | "invalid"): void {
  ghostState = state;
  if (footprintRingMat && footprintFillMat) {
    if (state === "invalid") {
      footprintRingMat.color.setHex(0xe74c3c);
      footprintFillMat.color.setHex(0xe74c3c);
      footprintFillMat.opacity = 0.24;
    } else if (state === "pinned") {
      footprintRingMat.color.setHex(0xf6c445);
      footprintFillMat.color.setHex(0x2ecc71);
      footprintFillMat.opacity = 0.26;
    } else {
      footprintRingMat.color.setHex(0x2ecc71);
      footprintFillMat.color.setHex(0x2ecc71);
      footprintFillMat.opacity = 0.2;
    }
  }

  if (!ghostModelGroup) return;
  const validTint = new THREE.Color(0x5ae696);
  const invalidTint = new THREE.Color(0xff6b6b);

  ghostModelGroup.traverse((obj) => {
    if (obj instanceof THREE.Mesh) {
      const mats = Array.isArray(obj.material) ? obj.material : [obj.material];
      for (const m of mats) {
        if (m instanceof THREE.MeshStandardMaterial) {
          const baseColor =
            (m.userData.baseGhostColor as THREE.Color | undefined) ?? m.color;
          const baseEmissive =
            (m.userData.baseGhostEmissive as THREE.Color | undefined) ?? new THREE.Color(0x000000);
          if (state === "invalid") {
            m.color.copy(baseColor).lerp(invalidTint, 0.48);
            m.emissive.copy(baseEmissive).lerp(invalidTint, 0.35);
            m.emissiveIntensity = 0.45;
          } else {
            m.color.copy(baseColor).lerp(validTint, state === "pinned" ? 0.16 : 0.24);
            m.emissive.copy(baseEmissive).lerp(validTint, 0.22);
            m.emissiveIntensity = 0.28;
          }
        }
      }
    }
  });
}

function clearPlacementVisuals(): void {
  ghostLoadToken++;
  if (ghostModelGroup) {
    ghostHolder?.remove(ghostModelGroup);
    disposeGhostResources(ghostModelGroup);
    ghostModelGroup = null;
  }
  if (occupiedRingsGroup) {
    const children = [...occupiedRingsGroup.children];
    for (const child of children) {
      occupiedRingsGroup.remove(child);
      if (child instanceof THREE.Mesh) {
        child.geometry.dispose();
        if (Array.isArray(child.material)) {
          child.material.forEach((m) => m.dispose());
        } else {
          child.material.dispose();
        }
      }
    }
  }
  if (ghostHolder) ghostHolder.visible = false;
  if (placementGroup) placementGroup.visible = false;
}

function rebuildOccupiedRings(excludeId: string | null): void {
  if (!occupiedRingsGroup) return;
  const children = [...occupiedRingsGroup.children];
  for (const child of children) {
    occupiedRingsGroup.remove(child);
    if (child instanceof THREE.Mesh) {
      child.geometry.dispose();
      if (Array.isArray(child.material)) {
        child.material.forEach((m) => m.dispose());
      } else {
        child.material.dispose();
      }
    }
  }

  const allSpots = [
    ...props.island.units.map((u) => ({
      id: u.id,
      x: u.position_x,
      y: u.position_y,
      z: u.position_z,
    })),
    ...(props.island.structures ?? []).map((s) => ({
      id: s.id,
      x: s.position_x,
      y: s.position_y,
      z: s.position_z,
    })),
  ];

  for (const spot of allSpots) {
    if (excludeId && spot.id === excludeId) continue;
    const y = spot.y + 0.025;
    const fill = new THREE.Mesh(
      new THREE.CircleGeometry(1.15, 32),
      new THREE.MeshBasicMaterial({
        color: 0xf39c12,
        transparent: true,
        opacity: 0.14,
        depthWrite: false,
        side: THREE.DoubleSide,
      }),
    );
    fill.rotation.x = -Math.PI / 2;
    fill.position.set(spot.x, y, spot.z);
    occupiedRingsGroup.add(fill);

    const ring = new THREE.Mesh(
      new THREE.RingGeometry(1.06, 1.17, 32),
      new THREE.MeshBasicMaterial({
        color: 0xe67e22,
        transparent: true,
        opacity: 0.45,
        depthWrite: false,
        side: THREE.DoubleSide,
      }),
    );
    ring.rotation.x = -Math.PI / 2;
    ring.position.set(spot.x, y + 0.002, spot.z);
    occupiedRingsGroup.add(ring);
  }
}

function updateGhostScaleVisual(): void {
  if (ghostModelGroup) {
    ghostModelGroup.scale.setScalar(activeScale.value);
  }
  if (ghostHolder) {
    for (const child of ghostHolder.children) {
      if (child.userData.isFootprintIndicator) {
        child.scale.setScalar(activeScale.value);
      }
    }
  }
}

async function setupPlacementMode(draft: PlacementModeDraft | null | undefined): Promise<void> {
  pinnedSpot.value = null;
  hoverValid.value = false;
  statusReason.value = null;

  if (!draft || !scene || !placementGroup || !ghostHolder) {
    clearPlacementVisuals();
    return;
  }

  clearPlacementVisuals();
  placementGroup.visible = true;
  selectedDecorId.value = null;

  const isDecorMode = draft.mode === "create-decor" || draft.mode === "move-decor";
  activeRotationY.value = isDecorMode ? draft.rotation_y : 0;
  activeScale.value =
    draft.mode === "create-decor"
      ? draft.scale
      : draft.mode === "move-decor"
        ? draft.decor.scale
        : 1.0;

  if (draft.mode === "create-decor") {
    const modular = isModularTileAsset(draft.asset_type);
    snapToGrid.value = draft.snap_to_grid ?? modular;
    keepPlacing.value = draft.continuous ?? modular;
  } else if (draft.mode === "move-decor") {
    snapToGrid.value = isModularTileAsset(draft.decor.asset_type);
    keepPlacing.value = false;
  } else {
    snapToGrid.value = false;
    keepPlacing.value = false;
  }

  updateGhostScaleVisual();

  const excludeId =
    draft.mode === "move-unit"
      ? draft.unit.id
      : draft.mode === "move-structure"
        ? draft.structure.id
        : null;
  rebuildOccupiedRings(excludeId);

  const myToken = ++ghostLoadToken;
  const holder = new THREE.Group();

  if (draft.mode === "create-decor" || draft.mode === "move-decor") {
    const assetType = draft.mode === "create-decor" ? draft.asset_type : draft.decor.asset_type;
    try {
      const loaded = await loadDecorAsset(assetType, true);
      holder.add(loaded);
    } catch {
      const box = new THREE.Mesh(
        new THREE.CylinderGeometry(0.35, 0.45, 0.8, 12),
        new THREE.MeshStandardMaterial({ color: 0x5ab847 }),
      );
      box.position.y = 0.4;
      box.userData.isLocalPlacementGeo = true;
      holder.add(box);
    }
    holder.rotation.y = activeRotationY.value;
    holder.scale.setScalar(activeScale.value);
  } else {
    const buildingType =
      draft.mode === "create-structure"
        ? draft.building_type
        : draft.mode === "move-unit"
          ? draft.unit.building_type
          : draft.structure.building_type;
    const customUrl =
      draft.mode === "create-structure"
        ? draft.custom_model_url
        : draft.mode === "move-structure"
          ? draft.structure.custom_model_url
          : null;
    const customScale =
      draft.mode === "create-structure"
        ? draft.custom_model_scale
        : draft.mode === "move-structure"
          ? draft.structure.custom_model_scale
          : null;
    const customYOffset =
      draft.mode === "create-structure"
        ? draft.custom_model_y_offset
        : draft.mode === "move-structure"
          ? draft.structure.custom_model_y_offset
          : null;

    if (customUrl) {
      const plinth = new THREE.Mesh(
        new THREE.CylinderGeometry(0.92, 1.02, 0.14, 24),
        new THREE.MeshStandardMaterial({ color: 0xa59e92, roughness: 0.9 }),
      );
      plinth.position.y = 0.07;
      plinth.userData.isLocalPlacementGeo = true;
      holder.add(plinth);

      try {
        const loaded = await loadCustom3dModel(
          customUrl,
          customScale ?? 1.0,
          (customYOffset ?? 0.0) + 0.14,
        );
        holder.add(loaded);
      } catch {
        const fallback = createBuildingMesh(buildingType, props.island.biome);
        fallback.traverse((o) => {
          if (o instanceof THREE.Mesh) o.userData.isLocalPlacementGeo = true;
        });
        holder.add(fallback);
      }
    } else {
      const modelKey =
        draft.mode === "move-unit"
          ? resolveBuildingModelKey(buildingType, draft.unit.upgrade_level)
          : buildingType;
      try {
        const loaded = await loadBuiltInBuilding(modelKey);
        holder.add(loaded);
      } catch {
        const fallback = createBuildingMesh(buildingType, props.island.biome);
        fallback.traverse((o) => {
          if (o instanceof THREE.Mesh) o.userData.isLocalPlacementGeo = true;
        });
        holder.add(fallback);
      }
    }
  }

  if (myToken !== ghostLoadToken || !ghostHolder) {
    disposeGhostResources(holder);
    return;
  }

  prepareGhostMaterials(holder);
  ghostModelGroup = holder;
  ghostHolder.add(holder);
  setGhostVisualState(ghostState);
}

function isWaterObjectName(obj: THREE.Object3D): boolean {
  let curr: THREE.Object3D | null = obj;
  while (curr && curr !== islandRoot) {
    const lower = curr.name.toLowerCase();
    if (
      lower.includes("pond") ||
      lower.includes("lagoon") ||
      lower.includes("stream") ||
      lower.includes("water")
    ) {
      return true;
    }
    curr = curr.parent;
  }
  return false;
}

const downRaycaster = new THREE.Raycaster();
const downOrigin = new THREE.Vector3();
const downDir = new THREE.Vector3(0, -1, 0);

function activePlacementAssetType(): string | null {
  const d = props.placementDraft;
  if (!d) return null;
  if (d.mode === "create-decor") return d.asset_type;
  if (d.mode === "move-decor") return d.decor.asset_type;
  return null;
}

function isModularOrPathDecor(assetType: string): boolean {
  return isRoadAsset(assetType) || assetType.startsWith("water_stream_") || isStairsAsset(assetType);
}

function evaluatePlacementPoint(clientX: number, clientY: number): RaycastPlacementResult {
  if (!camera || !canvasHost.value || !islandRoot) {
    return { onTerrain: false, valid: false, reason: "Move cursor over the island landmass" };
  }

  const terrainTargets =
    (islandRoot.userData.terrainSurfaceMeshes as THREE.Object3D[] | undefined) ?? [];
  if (terrainTargets.length === 0) {
    return { onTerrain: false, valid: false, reason: "Loading island terrain..." };
  }

  const rect = canvasHost.value.getBoundingClientRect();
  pointer.x = ((clientX - rect.left) / rect.width) * 2 - 1;
  pointer.y = -((clientY - rect.top) / rect.height) * 2 + 1;

  raycaster.setFromCamera(pointer, camera);
  const hits = raycaster.intersectObjects(terrainTargets, true);
  if (hits.length === 0) {
    return { onTerrain: false, valid: false, reason: "Move cursor over the island landmass" };
  }

  const hit = hits[0];
  let x = hit.point.x;
  let y = hit.point.y;
  let z = hit.point.z;
  let evalObj = hit.object;
  let evalFace = hit.face;

  const isDecorMode =
    props.placementDraft?.mode === "create-decor" || props.placementDraft?.mode === "move-decor";
  const decorAssetType = activePlacementAssetType();

  if (isDecorMode && snapToGrid.value) {
    const sx = Math.round(x / 1.2) * 1.2;
    const sz = Math.round(z / 1.2) * 1.2;
    downOrigin.set(sx, 6.0, sz);
    downRaycaster.set(downOrigin, downDir);
    const snapHits = downRaycaster.intersectObjects(terrainTargets, true);
    if (snapHits.length === 0) {
      return {
        onTerrain: true,
        valid: false,
        x: sx,
        y,
        z: sz,
        reason: "Snap spot is off the island",
      };
    }
    x = sx;
    z = sz;
    y = snapHits[0].point.y;
    evalObj = snapHits[0].object;
    evalFace = snapHits[0].face;
  }

  if (isWaterObjectName(evalObj) && (!isDecorMode || (decorAssetType && isRoadAsset(decorAssetType)))) {
    return {
      onTerrain: true,
      valid: false,
      x,
      y,
      z,
      reason: isDecorMode ? "Cannot place roads on water" : "Cannot build on water",
    };
  }
  const minY = isDecorMode ? -0.05 : 0.02;
  if (y < minY) {
    return { onTerrain: true, valid: false, x, y, z, reason: "Too close to the water" };
  }
  if (Math.abs(x) > 7.4 || Math.abs(z) > 6.6) {
    return { onTerrain: true, valid: false, x, y, z, reason: "Too close to the island edge" };
  }

  if (evalFace) {
    const worldNormal = evalFace.normal.clone().transformDirection(evalObj.matrixWorld);
    const minNormalY = !isDecorMode
      ? 0.85
      : decorAssetType && isStairsAsset(decorAssetType)
        ? 0.22
        : decorAssetType === "water_waterfall_pool"
          ? 0.35
          : 0.72;
    if (worldNormal.y < minNormalY) {
      return {
        onTerrain: true,
        valid: false,
        x,
        y,
        z,
        reason: minNormalY >= 0.7 ? "Slope is too steep (cliff edge)" : "Slope is too steep",
      };
    }
  }

  const excludeId =
    props.placementDraft?.mode === "move-unit"
      ? props.placementDraft.unit.id
      : props.placementDraft?.mode === "move-structure"
        ? props.placementDraft.structure.id
        : null;
  const minBuildingDist = !isDecorMode
    ? 1.35
    : decorAssetType && isRoadAsset(decorAssetType)
      ? 0.78
      : decorAssetType && isStairsAsset(decorAssetType)
        ? 0.85
        : decorAssetType === "water_lake"
          ? 1.25
          : decorAssetType && isWaterDecorAsset(decorAssetType)
            ? 1.05
            : 0.95;

  const obstacles = [
    ...props.island.units.map((u) => ({ id: u.id, x: u.position_x, z: u.position_z })),
    ...(props.island.structures ?? []).map((s) => ({ id: s.id, x: s.position_x, z: s.position_z })),
  ];
  for (const ob of obstacles) {
    if (excludeId && ob.id === excludeId) continue;
    if (Math.hypot(ob.x - x, ob.z - z) < minBuildingDist) {
      return {
        onTerrain: true,
        valid: false,
        x,
        y,
        z,
        reason: "Too close to another structure",
      };
    }
  }

  if (isDecorMode && decorAssetType) {
    const movedDecorId =
      props.placementDraft?.mode === "move-decor" ? props.placementDraft.decor.id : null;
    for (const d of props.island.decor ?? []) {
      if (movedDecorId && d.id === movedDecorId) continue;

      const bridgeOrLilyOnWater =
        ((decorAssetType === "wooden_bridge" || decorAssetType === "lily_pad") &&
          isWaterDecorAsset(d.asset_type)) ||
        (isWaterDecorAsset(decorAssetType) &&
          (d.asset_type === "wooden_bridge" || d.asset_type === "lily_pad"));
      if (bridgeOrLilyOnWater) continue;

      const minDecorDist =
        isModularOrPathDecor(decorAssetType) && isModularOrPathDecor(d.asset_type) ? 0.5 : 0.55;
      if (Math.hypot(d.position_x - x, d.position_z - z) < minDecorDist) {
        return {
          onTerrain: true,
          valid: false,
          x,
          y,
          z,
          reason: "Too close to another object",
        };
      }
    }
  }

  return { onTerrain: true, valid: true, x, y, z, reason: null };
}

function rotateGhostDecor(): void {
  audio.sfx.playClick();
  const step = snapToGrid.value ? Math.PI / 2 : Math.PI / 4;
  activeRotationY.value = (activeRotationY.value + step) % (Math.PI * 2);
  if (ghostModelGroup) {
    ghostModelGroup.rotation.y = activeRotationY.value;
  }
}

function stepGhostScale(delta: number): void {
  audio.sfx.playClick();
  activeScale.value = Number(Math.max(0.5, Math.min(2.0, activeScale.value + delta)).toFixed(2));
  updateGhostScaleVisual();
}

function toggleGridSnap(): void {
  audio.sfx.playClick();
  snapToGrid.value = !snapToGrid.value;
  if (snapToGrid.value) {
    const q = Math.PI / 2;
    activeRotationY.value = (Math.round(activeRotationY.value / q) * q) % (Math.PI * 2);
    if (ghostModelGroup) {
      ghostModelGroup.rotation.y = activeRotationY.value;
    }
  }
}

function handleMoveSelectedDecor(): void {
  if (!selectedDecor.value) return;
  audio.sfx.playClick();
  const decor = selectedDecor.value;
  selectedDecorId.value = null;
  emit("start-move-decor", decor);
}

function handleRotateSelectedDecor(): void {
  if (!selectedDecor.value) return;
  audio.sfx.playClick();
  emit("rotate-decor", selectedDecor.value);
}

function handleScaleSelectedDecor(delta: number): void {
  if (!selectedDecor.value) return;
  audio.sfx.playClick();
  const nextScale = Number(
    Math.max(0.5, Math.min(2.0, selectedDecor.value.scale + delta)).toFixed(2),
  );
  emit("scale-decor", selectedDecor.value, nextScale);
}

function handleDeleteSelectedDecor(): void {
  if (!selectedDecor.value) return;
  audio.sfx.playClick();
  const decor = selectedDecor.value;
  selectedDecorId.value = null;
  emit("delete-decor", decor);
}

function repickSpot(): void {
  audio.sfx.playClick();
  pinnedSpot.value = null;
  hoverValid.value = false;
  statusReason.value = null;
  if (ghostHolder) ghostHolder.visible = false;
}

function resetPinnedSpot(): void {
  pinnedSpot.value = null;
  hoverValid.value = false;
  statusReason.value = null;
  if (ghostHolder) ghostHolder.visible = false;
}

function handleConfirmPlacement(): void {
  if (!pinnedSpot.value || props.placingBusy) return;
  const isDecorMode =
    props.placementDraft?.mode === "create-decor" || props.placementDraft?.mode === "move-decor";
  emit("confirm-placement", {
    ...pinnedSpot.value,
    rotation_y: isDecorMode ? activeRotationY.value : undefined,
    scale: isDecorMode ? activeScale.value : undefined,
    keepPlacing: props.placementDraft?.mode === "create-decor" ? keepPlacing.value : false,
  });
}

function handleCancelPlacement(): void {
  audio.sfx.playClick();
  emit("cancel-placement");
}

function handleKeyDown(ev: KeyboardEvent): void {
  if (!props.placementDraft) return;
  if (ev.key === "Escape") {
    ev.preventDefault();
    emit("cancel-placement");
  } else if (ev.key === "Enter" && pinnedSpot.value && !props.placingBusy) {
    ev.preventDefault();
    handleConfirmPlacement();
  } else if (isDecorPlacement.value && !props.placingBusy) {
    if (ev.key === "r" || ev.key === "R") {
      ev.preventDefault();
      rotateGhostDecor();
    } else if (ev.key === "[") {
      ev.preventDefault();
      stepGhostScale(-0.15);
    } else if (ev.key === "]") {
      ev.preventDefault();
      stepGhostScale(0.15);
    } else if (ev.key === "g" || ev.key === "G") {
      ev.preventDefault();
      toggleGridSnap();
    }
  }
}

function playFogClearAnimation(unitId: string): void {
  const ctrl = fogControllers.get(unitId);
  if (!ctrl) return;
  clearingUnitIds.value.add(unitId);
  ctrl.triggerClear(() => {
    clearingUnitIds.value.delete(unitId);
    fogControllers.delete(unitId);
  });
}

function playUpgradeAnimation(unitId: string): void {
  const anchor = unitAnchors.get(unitId);
  const targetObj = unitObjects.get(unitId);
  if (!anchor || !scene) return;

  const group = new THREE.Group();
  group.position.copy(anchor);
  scene.add(group);

  const geo = new THREE.OctahedronGeometry(0.11, 0);
  const colors = [0xffe066, 0xffb703, 0xfff3b0, 0x10b981];
  const particles: { mesh: THREE.Mesh; vel: THREE.Vector3; life: number; maxLife: number }[] = [];

  for (let i = 0; i < 42; i++) {
    const mat = new THREE.MeshBasicMaterial({
      color: colors[i % colors.length],
      transparent: true,
      opacity: 1,
    });
    const mesh = new THREE.Mesh(geo, mat);
    const a = (i / 42) * Math.PI * 2;
    const r = 0.35 + Math.random() * 0.7;
    mesh.position.set(Math.cos(a) * r, 0.3 + Math.random() * 1.4, Math.sin(a) * r);
    group.add(mesh);
    particles.push({
      mesh,
      vel: new THREE.Vector3(Math.cos(a) * 1.3, 1.8 + Math.random() * 1.8, Math.sin(a) * 1.3),
      life: 0,
      maxLife: 1.05 + Math.random() * 0.35,
    });
  }

  upgradeBursts.push({ group, particles, targetObj, elapsed: 0 });
}

interface ScreenRect {
  left: number;
  right: number;
  top: number;
  bottom: number;
}

function unitTierIcon(unit: IslandUnitDto): string {
  if (unit.status === "locked") return "🔒";
  if (unit.is_foggy && !clearingUnitIds.value.has(unit.id)) return "☁️";
  if (unit.mastery_level > 0) return "★";
  return "▶";
}

function getBaseLabelTier(targetDist: number, isMobile: boolean): LabelTier {
  if (isMobile) {
    if (targetDist < 13) return "full";
    if (targetDist < 19.5) return "compact";
    return "minimal";
  }
  if (targetDist < 21) return "full";
  if (targetDist < 25) return "compact";
  return "minimal";
}

function estimateUnitLabelSize(
  unit: IslandUnitDto,
  tier: LabelTier,
  isMobile: boolean,
): { w: number; h: number } {
  if (tier === "icon") {
    return { w: isMobile ? 28 : 32, h: isMobile ? 24 : 28 };
  }
  if (tier === "minimal") {
    const maxW = isMobile ? 72 : 95;
    const textW = Math.min(unit.title.length * (isMobile ? 6.2 : 6.8), maxW);
    return { w: textW + (isMobile ? 22 : 28), h: isMobile ? 22 : 25 };
  }
  if (tier === "compact") {
    const maxW = isMobile ? 110 : 140;
    const textW = Math.min(unit.title.length * (isMobile ? 6.5 : 7.6), maxW);
    return { w: textW + (isMobile ? 26 : 36), h: isMobile ? 25 : 29 };
  }
  const maxW = isMobile ? 134 : 220;
  const textW = Math.min(unit.title.length * (isMobile ? 6.6 : 8.2), maxW);
  const hasSub =
    unit.status === "locked" ||
    unit.status === "ready" ||
    unit.is_foggy ||
    unit.mastery_level > 0;
  return {
    w: Math.min(textW + (isMobile ? 22 : 34), isMobile ? 152 : 260),
    h: hasSub ? (isMobile ? 35 : 44) : isMobile ? 26 : 34,
  };
}

function estimateStructureLabelSize(
  structure: IslandStructureDto,
  tier: LabelTier,
  isMobile: boolean,
): { w: number; h: number } {
  if (tier === "icon") {
    return { w: isMobile ? 28 : 32, h: isMobile ? 24 : 28 };
  }
  if (tier === "minimal") {
    const maxW = isMobile ? 72 : 95;
    const textW = Math.min((structure.title.length + 2) * (isMobile ? 6.2 : 6.8), maxW);
    return { w: textW + (isMobile ? 20 : 26), h: isMobile ? 22 : 25 };
  }
  if (tier === "compact") {
    const maxW = isMobile ? 110 : 140;
    const textW = Math.min((structure.title.length + 2) * (isMobile ? 6.5 : 7.6), maxW);
    return { w: textW + (isMobile ? 24 : 32), h: isMobile ? 25 : 29 };
  }
  const maxW = isMobile ? 134 : 220;
  const textW = Math.min((structure.title.length + 2) * (isMobile ? 6.6 : 8.2), maxW);
  return {
    w: Math.min(textW + (isMobile ? 22 : 34), isMobile ? 152 : 260),
    h: isMobile ? 35 : 44,
  };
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
  const w = canvasHost.value.clientWidth;
  const h = canvasHost.value.clientHeight;
  if (
    !overlaysDirty &&
    w === prevW &&
    h === prevH &&
    !matricesDiffer(camera.matrixWorld, prevView) &&
    !matricesDiffer(camera.projectionMatrix, prevProj)
  ) {
    return;
  }
  prevW = w;
  prevH = h;
  prevView.copy(camera.matrixWorld);
  prevProj.copy(camera.projectionMatrix);
  overlaysDirty = false;

  const isMobile = w < 640;
  const targetDist = controls ? camera.position.distanceTo(controls.target) : camera.position.length();
  const baseTier = getBaseLabelTier(targetDist, isMobile);

  type Candidate =
    | {
        kind: "unit";
        unit: IslandUnitDto;
        visible: boolean;
        topX: number;
        topY: number;
        bottomX: number;
        bottomY: number;
        camDist: number;
        tier: LabelTier;
        zIndex: number;
        showTopBadge: boolean;
      }
    | {
        kind: "structure";
        structure: IslandStructureDto;
        visible: boolean;
        bottomX: number;
        bottomY: number;
        camDist: number;
        tier: LabelTier;
        zIndex: number;
      };

  const candidates: Candidate[] = [];
  for (const unit of props.island.units) {
    const anchor = unitAnchors.get(unit.id);
    if (!anchor) continue;

    const topLift = (unit.upgrade_level || 0) * 0.55;
    tmpTopWorld.copy(anchor);
    tmpTopWorld.y += 2.35 + topLift;
    tmpTopWorld.project(camera);

    tmpBottomWorld.copy(anchor);
    tmpBottomWorld.y += -0.05;
    tmpBottomWorld.z += 1.25;
    tmpBottomWorld.project(camera);

    candidates.push({
      kind: "unit",
      unit,
      visible: tmpBottomWorld.z < 1 && tmpBottomWorld.z > -1,
      topX: (tmpTopWorld.x * 0.5 + 0.5) * w,
      topY: (-tmpTopWorld.y * 0.5 + 0.5) * h,
      bottomX: (tmpBottomWorld.x * 0.5 + 0.5) * w,
      bottomY: (-tmpBottomWorld.y * 0.5 + 0.5) * h,
      camDist: camera.position.distanceTo(anchor),
      tier: "hidden",
      zIndex: 1,
      showTopBadge: false,
    });
  }

  for (const structure of props.island.structures ?? []) {
    const anchor = structureAnchors.get(structure.id);
    if (!anchor) continue;
    tmpBottomWorld.copy(anchor);
    tmpBottomWorld.y += -0.05;
    tmpBottomWorld.z += 1.25;
    tmpBottomWorld.project(camera);

    candidates.push({
      kind: "structure",
      structure,
      visible: tmpBottomWorld.z < 1 && tmpBottomWorld.z > -1,
      bottomX: (tmpBottomWorld.x * 0.5 + 0.5) * w,
      bottomY: (-tmpBottomWorld.y * 0.5 + 0.5) * h,
      camDist: camera.position.distanceTo(anchor),
      tier: "hidden",
      zIndex: 1,
    });
  }

  // Place closest-to-camera labels first so foreground buildings keep richer labels
  const byDist = [...candidates].sort((a, b) => a.camDist - b.camDist);
  const placedRects: ScreenRect[] = [];
  const tierFallbacks: LabelTier[] =
    baseTier === "full"
      ? ["full", "compact", "minimal", "icon"]
      : baseTier === "compact"
        ? ["compact", "minimal", "icon"]
        : ["minimal", "icon"];

  byDist.forEach((c, idx) => {
    c.zIndex = 100 + (byDist.length - idx);
    if (!c.visible) return;
    for (const candidateTier of tierFallbacks) {
      const size =
        c.kind === "unit"
          ? estimateUnitLabelSize(c.unit, candidateTier, isMobile)
          : estimateStructureLabelSize(c.structure, candidateTier, isMobile);
      const rect = makeRect(c.bottomX, c.bottomY, size.w, size.h);
      if (!placedRects.some((r) => rectsOverlap(rect, r))) {
        c.tier = candidateTier;
        placedRects.push(rect);
        break;
      }
    }
  });

  // Only show floating lock badge when in full tier and it won't cover another label
  const lockSize = isMobile ? 28 : 34;
  for (const c of byDist) {
    if (c.kind === "unit" && c.visible && c.tier === "full" && c.unit.status === "locked") {
      const lockRect = makeRect(c.topX, c.topY, lockSize, lockSize);
      if (!placedRects.some((r) => rectsOverlap(lockRect, r, 2))) {
        c.showTopBadge = true;
        placedRects.push(lockRect);
      }
    }
  }

  // Render farthest-to-closest so closer labels stack above farther ones
  const ordered = byDist.reverse();
  const nextUnits: UnitOverlay[] = [];
  const nextStructures: StructureOverlay[] = [];
  for (const c of ordered) {
    if (c.kind === "unit") {
      nextUnits.push({
        unit: c.unit,
        visible: c.visible,
        showTopBadge: c.showTopBadge,
        topX: c.topX,
        topY: c.topY,
        bottomX: c.bottomX,
        bottomY: c.bottomY,
        tier: c.tier,
        zIndex: c.zIndex,
      });
    } else {
      nextStructures.push({
        structure: c.structure,
        visible: c.visible,
        bottomX: c.bottomX,
        bottomY: c.bottomY,
        tier: c.tier,
        zIndex: c.zIndex,
      });
    }
  }

  unitOverlays.value = nextUnits;
  structureOverlays.value = nextStructures;
}

function handlePointerMove(ev: PointerEvent): void {
  if (!props.placementDraft || pinnedSpot.value || !ghostHolder) return;
  const result = evaluatePlacementPoint(ev.clientX, ev.clientY);
  if (result.onTerrain) {
    ghostHolder.visible = true;
    ghostHolder.position.set(result.x, result.y, result.z);
    setGhostVisualState(result.valid ? "valid" : "invalid");
    hoverValid.value = result.valid;
    statusReason.value = result.reason;
  } else {
    ghostHolder.visible = false;
    hoverValid.value = false;
    statusReason.value = result.reason;
  }
}

function handlePointerDown(ev: PointerEvent): void {
  pointerDownPos = { x: ev.clientX, y: ev.clientY };
}

function handlePointerUp(ev: PointerEvent): void {
  if (Math.hypot(ev.clientX - pointerDownPos.x, ev.clientY - pointerDownPos.y) > 6) return;

  if (props.placementDraft) {
    const result = evaluatePlacementPoint(ev.clientX, ev.clientY);
    if (result.onTerrain && result.valid) {
      pinnedSpot.value = { x: result.x, y: result.y, z: result.z };
      if (ghostHolder) {
        ghostHolder.visible = true;
        ghostHolder.position.set(result.x, result.y, result.z);
        setGhostVisualState("pinned");
      }
      hoverValid.value = true;
      statusReason.value = null;
      audio.sfx.playSelect();
    } else {
      statusReason.value = result.reason;
      if (!pinnedSpot.value && result.onTerrain && ghostHolder) {
        ghostHolder.visible = true;
        ghostHolder.position.set(result.x, result.y, result.z);
        setGhostVisualState("invalid");
      }
    }
    return;
  }

  if (!camera || !canvasHost.value) return;

  const rect = canvasHost.value.getBoundingClientRect();
  pointer.x = ((ev.clientX - rect.left) / rect.width) * 2 - 1;
  pointer.y = -((ev.clientY - rect.top) / rect.height) * 2 + 1;

  raycaster.setFromCamera(pointer, camera);
  const hits = raycaster.intersectObjects(
    pickTargets.map((t) => t.mesh),
    false,
  );
  if (hits.length > 0) {
    const match = pickTargets.find((t) => t.mesh === hits[0].object);
    if (match) {
      selectedDecorId.value = null;
      if (match.unit) {
        handleUnitPillClick(match.unit);
      } else if (match.structure) {
        emit("open-structure", match.structure);
      }
      return;
    }
  }

  const decorHits = raycaster.intersectObjects(
    decorPickTargets.map((t) => t.mesh),
    false,
  );
  if (decorHits.length > 0) {
    const dMatch = decorPickTargets.find((t) => t.mesh === decorHits[0].object);
    if (dMatch) {
      audio.sfx.playSelect();
      selectedDecorId.value = dMatch.decor.id;
      syncIslandScene();
      return;
    }
  }

  if (selectedDecorId.value) {
    selectedDecorId.value = null;
    syncIslandScene();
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

function resetCamera(): void {
  if (!camera || !controls) return;
  camera.position.copy(DEFAULT_CAMERA_POS);
  controls.target.copy(DEFAULT_TARGET);
  controls.update();
}

defineExpose({
  playFogClearAnimation,
  playUpgradeAnimation,
  resetPinnedSpot,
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
  camera = new THREE.PerspectiveCamera(42, host.clientWidth / host.clientHeight, 0.1, 160);
  camera.position.copy(DEFAULT_CAMERA_POS);

  renderer = createRenderer(host);
  disposeLighting = addStorybookLighting(scene, renderer, 16);
  ocean = createOcean(scene, 160, {
    biome: props.island.biome,
    waterLevel: ISLAND_WATER_LEVEL,
  });
  sunBloom = createSunBloomPipeline(renderer, scene, camera, host, props.island.biome);
  governor = createAdaptiveResolution(renderer, (pr) => sunBloom?.setPixelRatio(pr));

  controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  controls.dampingFactor = 0.07;
  controls.target.copy(DEFAULT_TARGET);
  controls.minDistance = 6.5;
  controls.maxDistance = 28;
  controls.maxPolarAngle = Math.PI / 2.25;
  controls.minPolarAngle = Math.PI / 6;

  placementGroup = new THREE.Group();
  placementGroup.visible = false;
  occupiedRingsGroup = new THREE.Group();
  placementGroup.add(occupiedRingsGroup);

  ghostHolder = new THREE.Group();
  ghostHolder.visible = false;

  footprintFillMat = new THREE.MeshBasicMaterial({
    color: 0x2ecc71,
    transparent: true,
    opacity: 0.2,
    depthWrite: false,
    side: THREE.DoubleSide,
  });
  const footprintFill = new THREE.Mesh(new THREE.CircleGeometry(0.95, 40), footprintFillMat);
  footprintFill.rotation.x = -Math.PI / 2;
  footprintFill.position.y = 0.035;
  footprintFill.userData.isFootprintIndicator = true;
  ghostHolder.add(footprintFill);

  footprintRingMat = new THREE.MeshBasicMaterial({
    color: 0x2ecc71,
    transparent: true,
    opacity: 0.9,
    depthWrite: false,
    side: THREE.DoubleSide,
  });
  const footprintRing = new THREE.Mesh(new THREE.RingGeometry(0.95, 1.18, 40), footprintRingMat);
  footprintRing.rotation.x = -Math.PI / 2;
  footprintRing.position.y = 0.038;
  footprintRing.userData.isFootprintIndicator = true;
  ghostHolder.add(footprintRing);

  placementGroup.add(ghostHolder);
  scene.add(placementGroup);

  syncIslandScene();
  if (props.placementDraft) {
    void setupPlacementMode(props.placementDraft);
  }

  renderer.domElement.addEventListener("pointermove", handlePointerMove);
  renderer.domElement.addEventListener("pointerdown", handlePointerDown);
  renderer.domElement.addEventListener("pointerup", handlePointerUp);
  renderer.domElement.addEventListener("webglcontextlost", handleContextLost);
  renderer.domElement.addEventListener("webglcontextrestored", handleContextRestored);
  window.addEventListener("resize", handleResize);
  window.addEventListener("keydown", handleKeyDown);

  const clock = new THREE.Clock();
  const animate = (now: number) => {
    animationFrameId = requestAnimationFrame(animate);
    if (props.paused || document.hidden || contextLost) {
      clock.getDelta();
      governor?.reset();
      return;
    }
    governor?.tick(now);

    const delta = Math.min(0.05, clock.getDelta());
    const elapsed = clock.elapsedTime;

    ocean?.update(elapsed);
    anim.refresh(islandRoot, elapsed);
    anim.setTime(elapsed);

    for (const [id, ctrl] of fogControllers.entries()) {
      const alive = ctrl.update(elapsed, delta);
      if (!alive) fogControllers.delete(id);
    }

    for (let i = upgradeBursts.length - 1; i >= 0; i--) {
      const b = upgradeBursts[i];
      b.elapsed += delta;
      if (b.targetObj && b.elapsed < 0.65) {
        const s = 1 + Math.sin((b.elapsed / 0.65) * Math.PI) * 0.12;
        b.targetObj.scale.setScalar(s);
      } else if (b.targetObj) {
        b.targetObj.scale.setScalar(1);
      }
      let anyAlive = false;
      for (const p of b.particles) {
        p.life += delta;
        if (p.life < p.maxLife) {
          anyAlive = true;
          const prog = p.life / p.maxLife;
          p.mesh.position.addScaledVector(p.vel, delta);
          p.vel.y -= 1.2 * delta;
          p.mesh.rotation.y += delta * 5;
          (p.mesh.material as THREE.MeshBasicMaterial).opacity = 1 - prog;
        } else {
          (p.mesh.material as THREE.MeshBasicMaterial).opacity = 0;
        }
      }
      if (!anyAlive) {
        b.group.removeFromParent();
        const geos = new Set<THREE.BufferGeometry>();
        for (const p of b.particles) {
          if (!geos.has(p.mesh.geometry)) {
            p.mesh.geometry.dispose();
            geos.add(p.mesh.geometry);
          }
          (p.mesh.material as THREE.Material).dispose();
        }
        upgradeBursts.splice(i, 1);
      }
    }

    for (const obj of anim.locks) {
      const baseY = (obj.userData.baseLockY as number) ?? 2.05;
      obj.position.y = baseY + Math.sin(elapsed * 2.2) * 0.08;
      obj.rotation.y = Math.sin(elapsed * 0.9) * 0.22;
    }
    for (const obj of anim.rings) {
      const pulse = 1 + Math.sin(elapsed * 3.0) * 0.05;
      obj.scale.set(pulse, pulse, 1);
    }
    for (const obj of anim.rotors) {
      obj.rotation.z = elapsed * 1.1;
    }
    for (const obj of anim.boats) {
      obj.position.y = -0.25 + Math.sin(elapsed * 2.1) * 0.04;
      obj.rotation.z = Math.sin(elapsed * 1.7) * 0.04;
    }
    for (const obj of anim.floes) {
      const phase = (obj.userData.floePhase as number) || 0;
      const baseY = (obj.userData.baseY as number) ?? -0.34;
      obj.position.y = baseY + Math.sin(elapsed * 1.6 + phase) * 0.035;
    }

    if (ghostHolder?.visible) {
      ghostHolder.traverse((obj) => {
        if (obj.userData.isMillRotor) obj.rotation.z = elapsed * 1.1;
      });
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

function islandVisualFingerprint(isl: IslandTopicDto): string {
  return JSON.stringify([
    isl.id,
    isl.biome,
    isl.units.map((u) => [
      u.id,
      u.building_type,
      u.status,
      u.upgrade_level,
      u.is_foggy,
      u.fog_intensity,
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
  ]);
}

let lastIslandFingerprint = islandVisualFingerprint(props.island);

watch(
  () => props.island,
  (nextIsland) => {
    const fp = islandVisualFingerprint(nextIsland);
    if (fp === lastIslandFingerprint) return;
    lastIslandFingerprint = fp;
    syncIslandScene();
    if (props.placementDraft) {
      const excludeId =
        props.placementDraft.mode === "move-unit"
          ? props.placementDraft.unit.id
          : props.placementDraft.mode === "move-structure"
            ? props.placementDraft.structure.id
            : null;
      rebuildOccupiedRings(excludeId);
    }
  },
  { deep: true },
);

watch(
  () => props.placementDraft,
  (draft) => {
    syncIslandScene();
    void setupPlacementMode(draft);
  },
);

onBeforeUnmount(() => {
  cancelAnimationFrame(animationFrameId);
  clearPlacementVisuals();
  if (ghostHolder) {
    ghostHolder.children.forEach((child) => {
      if (child instanceof THREE.Mesh) child.geometry.dispose();
    });
  }
  footprintRingMat?.dispose();
  footprintFillMat?.dispose();
  disposeRemainingFog();
  disposeTerrainCustomResources(islandRoot);
  ocean?.dispose();
  ocean = null;
  sunBloom?.dispose();
  sunBloom = null;
  disposeLighting?.();
  window.removeEventListener("resize", handleResize);
  window.removeEventListener("keydown", handleKeyDown);
  renderer?.domElement.removeEventListener("pointermove", handlePointerMove);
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

.scene-shell.placing-cursor .canvas-host {
  cursor: crosshair;
}

.canvas-host {
  position: relative;
  overflow: hidden;
  width: 100%;
  height: 100%;
}

.overlay-layer {
  position: absolute;
  inset: 0;
  z-index: 1;
  pointer-events: none;
  overflow: hidden;
  transition: opacity 0.18s ease;
}

.overlay-layer.placement-dimmed {
  opacity: 0.45;
}

.overlay-layer.placement-dimmed button {
  pointer-events: none;
}

.placement-hud {
  position: fixed;
  left: 50%;
  bottom: 20px;
  transform: translateX(-50%);
  width: min(720px, calc(100vw - 40px));
  padding: 12px 16px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px 14px;
  z-index: 35;
}

.placement-top {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 220px;
  flex: 1;
}

.placement-title-block {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.placement-title {
  font-family: "Fredoka", "Nunito", sans-serif;
  font-size: 16px;
  font-weight: 700;
  color: var(--bs-ink);
}

.placement-cost-pill {
  font-size: 12px;
  font-weight: 800;
  background: var(--bs-surface-muted);
  border: 1.5px solid var(--bs-border);
  padding: 2px 8px;
  border-radius: 999px;
}

.placement-cost-pill.free {
  background: var(--bs-emerald-soft);
  border-color: var(--bs-emerald-border);
  color: var(--bs-emerald-deep);
}

.placement-status {
  font-size: 12.5px;
  font-weight: 700;
  color: var(--bs-ink-muted);
}

.placement-status.ready {
  color: var(--bs-emerald-deep);
}

.placement-status.warn {
  color: var(--bs-rose-deep);
}

.placement-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 7px;
}

.small {
  padding: 7px 12px;
  font-size: 12px;
}

.lock-float-badge {
  position: absolute;
  transform: translate(-50%, -50%);
  pointer-events: auto;
  width: 34px;
  height: 34px;
  border-radius: 999px;
  border: 2px solid var(--bs-gold-deep);
  background: var(--bs-gold-soft);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 16px;
  cursor: pointer;
  box-shadow: 0 4px 10px rgba(15, 23, 42, 0.2);
}

.fog-actions-float {
  position: absolute;
  transform: translate(-50%, -50%);
  pointer-events: auto;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.clear-fog-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 6px 12px;
  border-radius: 999px;
  border: 2px solid var(--bs-purple-deep);
  border-bottom-width: 4px;
  background: var(--bs-purple);
  color: #ffffff;
  font-family: "Fredoka", "Nunito", sans-serif;
  font-size: 12px;
  font-weight: 700;
  white-space: nowrap;
  cursor: pointer;
  box-shadow: 0 6px 16px rgba(15, 23, 42, 0.2);
}

.shield-fog-pill {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 6px 11px;
  border-radius: 999px;
  border: 2px solid var(--bs-emerald-deep);
  border-bottom-width: 4px;
  background: var(--bs-emerald);
  color: #ffffff;
  font-family: "Fredoka", "Nunito", sans-serif;
  font-size: 12px;
  font-weight: 700;
  white-space: nowrap;
  cursor: pointer;
  box-shadow: 0 6px 14px rgba(15, 23, 42, 0.2);
}

.building-pill {
  position: absolute;
  transform: translate(-50%, -50%);
  pointer-events: auto;
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  padding: 5px 14px;
  cursor: pointer;
  white-space: nowrap;
  transition: transform 0.14s ease;
}

.building-pill:hover {
  transform: translate(-50%, -50%) scale(1.05);
}

.building-pill.tier-compact {
  padding: 4px 10px;
}

.building-pill.tier-compact .pill-title {
  font-size: 12.5px;
  max-width: 140px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.building-pill.tier-minimal {
  padding: 3px 8px;
}

.building-pill.tier-minimal .pill-title {
  font-size: 11.5px;
  max-width: 95px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.building-pill.tier-icon {
  padding: 4px 8px;
  line-height: 1;
}

.pill-icon-only {
  font-size: 13px;
  line-height: 1;
}

.fog-actions-float.is-compact .clear-fog-pill {
  padding: 3px 8px;
  font-size: 11px;
}

.building-pill.locked {
  background: rgba(248, 250, 252, 0.94);
  border-color: var(--bs-border-strong);
  color: var(--bs-ink-muted);
}

.building-pill.foggy {
  border-color: var(--bs-purple-border);
  background: var(--bs-purple-soft);
}

.building-pill.ready {
  border-color: var(--bs-emerald-border);
  background: var(--bs-emerald-soft);
}

.pill-title {
  font-family: "Fredoka", "Nunito", sans-serif;
  font-size: 14px;
  font-weight: 600;
  line-height: 1.2;
}

.pill-sub {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 11px;
  font-weight: 700;
  color: var(--bs-emerald-deep);
}

.dot-strip {
  display: inline-flex;
  align-items: center;
  gap: 3px;
}

.lvl-dot {
  width: 7px;
  height: 7px;
  border-radius: 999px;
  background: var(--bs-border-strong);
}

.lvl-dot.open {
  background: var(--bs-gold);
}

.lvl-dot.done {
  background: var(--bs-emerald);
}

.pill-locked-sub,
.pill-deco-sub {
  font-size: 10px;
  font-weight: 700;
  color: var(--bs-ink-muted);
}

.pill-fog-sub {
  font-size: 11px;
  font-weight: 700;
  color: var(--bs-purple-deep);
}

.pill-stars {
  font-size: 11px;
  color: var(--bs-gold);
  letter-spacing: 1px;
}

.pill-lvl-tag {
  display: inline-block;
  margin-left: 4px;
  padding: 0 6px;
  border-radius: 999px;
  background: var(--bs-gold-soft);
  border: 1px solid var(--bs-gold-border);
  color: #b45309;
  font-size: 10px;
  font-weight: 800;
}

.decor-action-hud {
  position: fixed;
  left: 50%;
  bottom: 78px;
  transform: translateX(-50%);
  width: min(560px, calc(100vw - 24px));
  padding: 10px 14px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px 12px;
  z-index: 34;
}

.decor-hud-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.decor-hud-title {
  font-family: "Fredoka", "Nunito", sans-serif;
  font-size: 15px;
  font-weight: 700;
}

.decor-hud-sub {
  font-size: 11px;
  font-weight: 700;
  color: var(--bs-emerald-deep);
}

.decor-hud-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
}

.close-decor-btn {
  border: 2px solid var(--bs-border);
  background: var(--bs-surface-muted);
  color: var(--bs-ink-body);
  width: 30px;
  height: 30px;
  border-radius: 999px;
  cursor: pointer;
  font-weight: 700;
}

.scale-stepper {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  background: var(--bs-surface-muted);
  border: 1.5px solid var(--bs-border);
  border-radius: 14px;
  padding: 2px 4px;
}

.step-btn {
  padding: 4px 8px !important;
  min-width: 26px;
  border-radius: 10px !important;
}

.scale-readout {
  font-size: 12px;
  font-weight: 800;
  color: var(--bs-ink-body);
  padding: 0 4px;
  min-width: 38px;
  text-align: center;
}

.toggle-chip.active {
  border-color: #10b981 !important;
  background: #ecfdf5 !important;
  color: #047857 !important;
}

@media (max-width: 640px) {
  .building-pill {
    padding: 3px 9px;
    max-width: 152px;
  }

  .pill-title {
    font-size: 11px;
    max-width: 134px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .building-pill.tier-compact {
    padding: 3px 8px;
    max-width: 130px;
  }

  .building-pill.tier-compact .pill-title {
    font-size: 11px;
    max-width: 110px;
  }

  .building-pill.tier-minimal {
    padding: 2px 7px;
    max-width: 92px;
  }

  .building-pill.tier-minimal .pill-title {
    font-size: 10.5px;
    max-width: 72px;
  }

  .building-pill.tier-icon {
    padding: 3px 6px;
  }

  .pill-icon-only {
    font-size: 12px;
  }

  .pill-locked-sub {
    display: none;
  }

  .pill-sub,
  .pill-stars,
  .pill-fog-sub,
  .pill-deco-sub {
    font-size: 9.5px;
  }

  .lock-float-badge {
    width: 28px;
    height: 28px;
    font-size: 13px;
  }

  .clear-fog-pill,
  .shield-fog-pill {
    padding: 3px 8px;
    font-size: 11px;
  }
}
</style>
