<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import {
  ArrowLeft,
  ChevronDown,
  Compass,
  Hammer,
  Map as MapIcon,
  Minus,
  Music,
  Pencil,
  Plus,
  RotateCcw,
  SkipForward,
  SlidersHorizontal,
  X,
} from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import AiTutorBubble from '../components/AiTutorBubble.vue';
import ArchipelagoScene from '../components/island/ArchipelagoScene.vue';
import BuildDecorModal from '../components/island/BuildDecorModal.vue';
import DecorativeStructureModal from '../components/island/DecorativeStructureModal.vue';
import FogReviewModal from '../components/island/FogReviewModal.vue';
import IslandScene from '../components/island/IslandScene.vue';
import UnitBuildingModal from '../components/island/UnitBuildingModal.vue';
import { useAudioStore } from '../stores/audio';
import { useAuthStore } from '../stores/auth';
import { isLandscapeAsset } from '../three/modelLibrary';
import type {
  ArchipelagoStateResponse,
  BiomeType,
  IslandDecorItem,
  IslandStructureDto,
  IslandTopicDto,
  IslandUnitDto,
  PlacementModeDraft,
  SubmitUnitReviewResponse,
  UpgradeUnitResponse,
} from '../types';

const route = useRoute();
const router = useRouter();
const audio = useAudioStore();
const auth = useAuthStore();

const state = ref<ArchipelagoStateResponse | null>(null);
const loading = ref(true);
const loadError = ref('');

const archipelagoSceneRef = ref<InstanceType<typeof ArchipelagoScene> | null>(null);
const islandSceneRef = ref<InstanceType<typeof IslandScene> | null>(null);

const selectedUnitId = ref<string | null>(null);
const reviewUnitId = ref<string | null>(null);
const tutorUnitId = ref<string | null>(null);
const selectedStructureId = ref<string | null>(null);
const showBuildModal = ref(false);
const savedBuildTab = ref<'landmarks' | 'landscape' | 'nature' | 'manage'>('landmarks');
const placementDraft = ref<PlacementModeDraft | null>(null);
const placingBusy = ref(false);
const azimuthRad = ref(0);
const mobileToolsOpen = ref(false);
const mobileCameraOpen = ref(false);

watch(
  () => route.fullPath,
  () => {
    mobileToolsOpen.value = false;
  },
);

const toastMsg = ref('');
const toastKind = ref<'info' | 'error'>('info');
let toastTimer: number | null = null;

function showToast(msg: string, kind: 'info' | 'error' = 'info') {
  toastMsg.value = msg;
  toastKind.value = kind;
  if (toastTimer !== null) {
    window.clearTimeout(toastTimer);
  }
  toastTimer = window.setTimeout(() => {
    toastMsg.value = '';
  }, 4200);
}

const routeTopicId = computed(() => {
  const id = route.params.id;
  return typeof id === 'string' && id.trim().length > 0 ? id : null;
});

const islands = computed(() => state.value?.islands ?? []);

const activeIsland = computed<IslandTopicDto | null>(() => {
  if (!routeTopicId.value) return null;
  return islands.value.find((i) => i.id === routeTopicId.value) ?? null;
});

const fogShieldHoursLeft = computed(() => {
  const until = activeIsland.value?.fog_shield_until;
  if (!until) return 0;
  const diffMs = new Date(until).getTime() - Date.now();
  return diffMs > 0 ? Math.ceil(diffMs / (1000 * 60 * 60)) : 0;
});

const isOwner = computed(() => activeIsland.value?.role === 'owner');

const activeUnit = computed<IslandUnitDto | null>(() => {
  if (!activeIsland.value || !selectedUnitId.value) return null;
  return activeIsland.value.units.find((u) => u.id === selectedUnitId.value) ?? null;
});

const reviewUnit = computed<IslandUnitDto | null>(() => {
  if (!activeIsland.value || !reviewUnitId.value) return null;
  return activeIsland.value.units.find((u) => u.id === reviewUnitId.value) ?? null;
});

const tutorUnit = computed<IslandUnitDto | null>(() => {
  if (!activeIsland.value) return null;
  const targetId = tutorUnitId.value ?? selectedUnitId.value ?? reviewUnitId.value;
  if (!targetId) return null;
  return activeIsland.value.units.find((u) => u.id === targetId) ?? null;
});

const activeStructure = computed<IslandStructureDto | null>(() => {
  if (!activeIsland.value || !selectedStructureId.value) return null;
  return activeIsland.value.structures.find((s) => s.id === selectedStructureId.value) ?? null;
});

const anyModalOpen = computed(() =>
  Boolean(activeUnit.value || reviewUnit.value || activeStructure.value || showBuildModal.value),
);

const overviewTotals = computed(() => {
  const list = islands.value;
  const totalFog = list.reduce((sum, i) => sum + i.due_reviews_count, 0);
  const totalBuilt = list.reduce((sum, i) => sum + i.completed_units, 0);
  const totalUnits = list.reduce((sum, i) => sum + i.total_units, 0);
  return { count: list.length, totalFog, totalBuilt, totalUnits };
});

function biomeLabel(biome: BiomeType): { emoji: string; label: string } {
  switch (biome) {
    case 'autumn':
      return { emoji: '🍂', label: 'Autumn Cove' };
    case 'tropical':
      return { emoji: '🌴', label: 'Tropical Lagoon' };
    case 'alpine':
      return { emoji: '🏔️', label: 'Alpine Peak' };
    default:
      return { emoji: '🌿', label: 'Meadow Isle' };
  }
}

async function fetchState(silent = false) {
  if (!silent) loading.value = true;
  loadError.value = '';
  try {
    state.value = await apiRequest<ArchipelagoStateResponse>('/archipelago/state');
  } catch (err) {
    loadError.value = err instanceof Error ? err.message : 'Failed to load archipelago state';
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  void fetchState(false);
  if (audio.bgmEnabled) {
    audio.sfx.startBgm();
  }
});

watch(
  () => routeTopicId.value,
  () => {
    selectedUnitId.value = null;
    reviewUnitId.value = null;
    tutorUnitId.value = null;
    selectedStructureId.value = null;
    showBuildModal.value = false;
    placementDraft.value = null;
    if (!state.value) {
      void fetchState(false);
    }
  },
);

function handleSelectIsland(island: IslandTopicDto) {
  audio.sfx.playSail();
  router.push(`/topics/${island.id}/island`);
}

function handleZoomIn() {
  audio.sfx.playClick();
  if (activeIsland.value) {
    islandSceneRef.value?.zoomIn();
  } else {
    archipelagoSceneRef.value?.zoomIn();
  }
}

function handleZoomOut() {
  audio.sfx.playClick();
  if (activeIsland.value) {
    islandSceneRef.value?.zoomOut();
  } else {
    archipelagoSceneRef.value?.zoomOut();
  }
}

function handleResetCamera() {
  audio.sfx.playClick();
  if (activeIsland.value) {
    islandSceneRef.value?.resetCamera();
  } else {
    archipelagoSceneRef.value?.resetCamera();
  }
}

function handleLockedUnitClick(unit: IslandUnitDto) {
  audio.sfx.playWrong();
  showToast(`🔒 "${unit.title}" unlocks after completing the previous unit!`, 'info');
}

async function handleUnitUpgraded(res: UpgradeUnitResponse) {
  islandSceneRef.value?.playUpgradeAnimation(res.unit_id);
  await fetchState(true);
  showToast(`✨ Building upgraded to Tier ${res.upgrade_level}!`);
}

function handleOpenReviewFromUnit(unit: IslandUnitDto) {
  selectedUnitId.value = null;
  reviewUnitId.value = unit.id;
}

async function handleClearFogWithShield(unit: IslandUnitDto) {
  if (!activeIsland.value) return;
  try {
    await apiRequest(`/topics/${activeIsland.value.id}/units/${unit.id}/clear-fog-shield`, {
      method: 'POST',
    });
    audio.sfx.playFogClear();
    islandSceneRef.value?.playFogClearAnimation(unit.id);
    selectedUnitId.value = null;
    reviewUnitId.value = null;
    await fetchState(true);
    showToast(`🛡️ Fog paused across this island for 48 hours! Your recall quizzes will wait for you.`);
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not use shield', 'error');
  }
}

async function handleReviewCleared(res: SubmitUnitReviewResponse) {
  islandSceneRef.value?.playFogClearAnimation(res.unit_id);
  await fetchState(true);
  showToast(
    `☀️ Fog cleared! +${res.wood_reward} 🪵 Wood, +${res.stone_reward} 🪨 Stone, +${res.xp_reward} XP`,
  );
}

async function handleSimulatedFog(msg: string) {
  await fetchState(true);
  showToast(msg);
}

function handleAskSprout(unit: IslandUnitDto) {
  tutorUnitId.value = unit.id;
  selectedUnitId.value = null;
  reviewUnitId.value = null;
  showToast(`🌱 Sprout AI is focused on "${unit.title}" — open the Sprout chat button below!`);
}

function handleStartMoveUnit(unit: IslandUnitDto) {
  selectedUnitId.value = null;
  placementDraft.value = { mode: 'move-unit', unit };
}

function handleStartPlaceFromCatalog(draft: PlacementModeDraft) {
  if (draft.mode === 'create-decor') {
    savedBuildTab.value =
      draft.source_tab ?? (isLandscapeAsset(draft.asset_type) ? 'landscape' : 'nature');
  } else {
    savedBuildTab.value = 'landmarks';
  }
  showBuildModal.value = false;
  placementDraft.value = draft;
}

function handleStartMoveStructure(structure: IslandStructureDto) {
  selectedStructureId.value = null;
  placementDraft.value = { mode: 'move-structure', structure };
}

function handleStartMoveDecor(decor: IslandDecorItem) {
  placementDraft.value = {
    mode: 'move-decor',
    decor,
    title: decor.asset_type,
    rotation_y: decor.rotation_y,
  };
}

async function handleRotateDecor(decor: IslandDecorItem) {
  try {
    await apiRequest(`/decor/${decor.id}`, {
      method: 'PATCH',
      body: JSON.stringify({
        position_x: decor.position_x,
        position_y: decor.position_y,
        position_z: decor.position_z,
        rotation_y: (decor.rotation_y + Math.PI / 4) % (Math.PI * 2),
        scale: decor.scale,
      }),
    });
    audio.sfx.playClick();
    await fetchState(true);
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not rotate prop', 'error');
  }
}

async function handleScaleDecor(decor: IslandDecorItem, nextScale: number) {
  try {
    await apiRequest(`/decor/${decor.id}`, {
      method: 'PATCH',
      body: JSON.stringify({
        position_x: decor.position_x,
        position_y: decor.position_y,
        position_z: decor.position_z,
        rotation_y: decor.rotation_y,
        scale: nextScale,
      }),
    });
    audio.sfx.playClick();
    await fetchState(true);
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not resize object', 'error');
  }
}

async function handleDeleteStructure(structureId: string) {
  try {
    const res = await apiRequest<{ wood_refunded: number; stone_refunded: number }>(
      `/structures/${structureId}`,
      { method: 'DELETE' },
    );
    selectedStructureId.value = null;
    audio.sfx.playClick();
    await fetchState(true);
    showToast(`Removed landmark (+${res.wood_refunded} 🪵, +${res.stone_refunded} 🪨 refunded).`);
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not remove landmark', 'error');
  }
}

async function handleDeleteDecor(decor: IslandDecorItem) {
  try {
    await apiRequest(`/decor/${decor.id}`, { method: 'DELETE' });
    audio.sfx.playClick();
    await fetchState(true);
    showToast('Removed island decor item.');
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Could not remove decor', 'error');
  }
}

async function handleConfirmPlacement(pos: {
  x: number;
  y: number;
  z: number;
  rotation_y?: number;
  scale?: number;
  keepPlacing?: boolean;
}) {
  if (!activeIsland.value || !placementDraft.value || placingBusy.value) return;
  placingBusy.value = true;
  const draft = placementDraft.value;
  try {
    if (draft.mode === 'create-structure') {
      await apiRequest(`/topics/${activeIsland.value.id}/structures`, {
        method: 'POST',
        body: JSON.stringify({
          title: draft.title,
          summary_content: draft.summary_content,
          building_type: draft.building_type,
          custom_model_id: draft.custom_model_id,
          position_x: pos.x,
          position_y: pos.y,
          position_z: pos.z,
        }),
      });
      showToast(`🏛️ Built "${draft.title}" on your island!`);
    } else if (draft.mode === 'move-unit') {
      await apiRequest(`/topics/${activeIsland.value.id}/units/${draft.unit.id}/position`, {
        method: 'PATCH',
        body: JSON.stringify({
          position_x: pos.x,
          position_y: pos.y,
          position_z: pos.z,
        }),
      });
      showToast(`📍 Relocated "${draft.unit.title}".`);
    } else if (draft.mode === 'move-structure') {
      await apiRequest(`/structures/${draft.structure.id}/position`, {
        method: 'PATCH',
        body: JSON.stringify({
          position_x: pos.x,
          position_y: pos.y,
          position_z: pos.z,
        }),
      });
      showToast(`📍 Relocated "${draft.structure.title}".`);
    } else if (draft.mode === 'create-decor') {
      await apiRequest(`/topics/${activeIsland.value.id}/decor`, {
        method: 'POST',
        body: JSON.stringify({
          asset_type: draft.asset_type,
          position_x: pos.x,
          position_y: pos.y,
          position_z: pos.z,
          rotation_y: pos.rotation_y ?? draft.rotation_y,
          scale: pos.scale ?? draft.scale,
        }),
      });
      if (pos.keepPlacing) {
        audio.sfx.playBuild();
        await fetchState(true);
        islandSceneRef.value?.resetPinnedSpot();
        showToast(`Placed ${draft.title} — click next spot or press Esc when done`);
        return;
      }
      showToast(`✨ Placed ${draft.title}!`);
    } else if (draft.mode === 'move-decor') {
      await apiRequest(`/decor/${draft.decor.id}`, {
        method: 'PATCH',
        body: JSON.stringify({
          position_x: pos.x,
          position_y: pos.y,
          position_z: pos.z,
          rotation_y: pos.rotation_y ?? draft.rotation_y,
          scale: pos.scale ?? draft.decor.scale,
        }),
      });
      showToast(`📍 Moved decor item.`);
    }

    audio.sfx.playBuild();
    placementDraft.value = null;
    await fetchState(true);
  } catch (err) {
    showToast(err instanceof Error ? err.message : 'Placement failed', 'error');
  } finally {
    placingBusy.value = false;
  }
}

function handleBackToCatalog() {
  const draft = placementDraft.value;
  placementDraft.value = null;
  if (draft?.mode === 'create-decor') {
    savedBuildTab.value =
      draft.source_tab ?? (isLandscapeAsset(draft.asset_type) ? 'landscape' : 'nature');
  } else {
    savedBuildTab.value = 'landmarks';
  }
  showBuildModal.value = true;
}
</script>

<template>
  <div class="relative w-full h-[calc(100vh-4rem)] overflow-hidden bg-[#CFEFFD]">
    <!-- Loading / Error State -->
    <div
      v-if="loading && !state"
      class="absolute inset-0 flex flex-col items-center justify-center gap-3 z-20"
    >
      <div class="card-chunky px-6 py-5 text-center">
        <div class="text-3xl mb-2 animate-bounce">⛵</div>
        <div class="font-display text-lg font-bold text-[#1E293B]">Charting the Archipelago...</div>
        <p class="text-xs font-bold text-gray-500 mt-1">Loading your islands, 3D houses & progress</p>
      </div>
    </div>

    <div
      v-else-if="loadError"
      class="absolute inset-0 flex flex-col items-center justify-center gap-3 z-20 p-4"
    >
      <div class="card-chunky max-w-md p-6 text-center space-y-3">
        <div class="text-3xl">🌊</div>
        <h2 class="font-display text-xl font-bold text-[#1E293B]">Could not load 3D Archipelago</h2>
        <p class="text-sm font-semibold text-rose-600">{{ loadError }}</p>
        <div class="flex justify-center gap-2">
          <button @click="fetchState(false)" class="btn-3d btn-green px-4 py-2 text-xs">Retry</button>
          <RouterLink to="/" class="btn-3d btn-white px-4 py-2 text-xs">Back to Quest Path</RouterLink>
        </div>
      </div>
    </div>

    <div
      v-else-if="routeTopicId && !activeIsland"
      class="absolute inset-0 flex flex-col items-center justify-center gap-3 z-20 p-4"
    >
      <div class="card-chunky max-w-md p-6 text-center space-y-3">
        <div class="text-3xl">🧭</div>
        <h2 class="font-display text-xl font-bold text-[#1E293B]">Island Not Found</h2>
        <p class="text-sm font-semibold text-gray-500">
          This topic is not enrolled on your archipelago yet.
        </p>
        <div class="flex justify-center gap-2">
          <RouterLink to="/archipelago" class="btn-3d btn-green px-4 py-2 text-xs">
            All Islands
          </RouterLink>
          <RouterLink :to="`/topics/${routeTopicId}`" class="btn-3d btn-white px-4 py-2 text-xs">
            Open Quest Path
          </RouterLink>
        </div>
      </div>
    </div>

    <!-- 3D WebGL Canvas -->
    <template v-else-if="state">
      <IslandScene
        v-if="activeIsland"
        ref="islandSceneRef"
        :island="activeIsland"
        :placement-draft="placementDraft"
        :placing-busy="placingBusy"
        :paused="anyModalOpen"
        @open-review="(u) => (reviewUnitId = u.id)"
        @clear-fog-shield="handleClearFogWithShield"
        @open-unit="(u) => (selectedUnitId = u.id)"
        @open-structure="(s) => (selectedStructureId = s.id)"
        @locked-unit-click="handleLockedUnitClick"
        @azimuth-change="(a) => (azimuthRad = a)"
        @confirm-placement="handleConfirmPlacement"
        @cancel-placement="placementDraft = null"
        @back-to-catalog="handleBackToCatalog"
        @start-move-decor="handleStartMoveDecor"
        @rotate-decor="handleRotateDecor"
        @scale-decor="handleScaleDecor"
        @delete-decor="handleDeleteDecor"
      />

      <ArchipelagoScene
        v-else
        ref="archipelagoSceneRef"
        :islands="islands"
        :paused="false"
        @select-island="handleSelectIsland"
        @azimuth-change="(a) => (azimuthRad = a)"
      />
    </template>

    <!-- Unified Floating Top HUD (Non-overlapping on Mobile + Side-by-Side on Desktop) -->
    <div
      v-if="state"
      class="pointer-events-none fixed top-[62px] sm:top-20 inset-x-3 sm:inset-x-5 z-20 flex flex-col lg:flex-row lg:items-start lg:justify-between gap-2"
    >
      <!-- Left Cluster: Back + Island/Archipelago Info + Mobile Tools Toggle + Mobile Resource Strip -->
      <div class="pointer-events-auto flex flex-col gap-1.5 min-w-0">
        <div class="flex items-center gap-1.5 sm:gap-2 min-w-0">
          <RouterLink
            v-if="activeIsland"
            to="/archipelago"
            @click="audio.sfx.playClick()"
            class="storybook-pill px-2.5 sm:px-3 py-1.5 text-xs font-extrabold text-[#1E293B] hover:border-[#10B981] inline-flex items-center gap-1.5 shrink-0"
            title="All Islands"
          >
            <ArrowLeft class="w-3.5 h-3.5 text-[#10B981]" />
            <span class="hidden sm:inline">All Islands</span>
          </RouterLink>
          <RouterLink
            v-else
            to="/"
            @click="audio.sfx.playClick()"
            class="storybook-pill px-2.5 sm:px-3 py-1.5 text-xs font-extrabold text-[#1E293B] hover:border-[#10B981] inline-flex items-center gap-1.5 shrink-0"
            title="Home"
          >
            <ArrowLeft class="w-3.5 h-3.5 text-[#10B981]" />
            <span class="hidden sm:inline">Home</span>
          </RouterLink>

          <!-- Single Island Info Pill -->
          <div
            v-if="activeIsland"
            class="storybook-pill px-2.5 sm:px-3.5 py-1 sm:py-1.5 inline-flex items-center gap-2 text-xs min-w-0 flex-1 sm:flex-initial max-w-full"
          >
            <span class="text-sm sm:text-base shrink-0">{{ activeIsland.icon_emoji }}</span>
            <div class="min-w-0">
              <div class="font-display text-xs sm:text-sm font-bold text-[#1E293B] leading-tight truncate">
                {{ activeIsland.title }}
              </div>
              <div class="text-[10px] sm:text-[11px] font-bold text-gray-500 flex items-center gap-1.5 truncate">
                <span class="hidden min-[400px]:inline truncate">
                  {{ biomeLabel(activeIsland.biome).emoji }} {{ biomeLabel(activeIsland.biome).label }}
                </span>
                <span class="hidden min-[400px]:inline">·</span>
                <span class="text-[#059669] shrink-0">
                  {{ activeIsland.completed_levels }}/{{ activeIsland.total_levels }} ({{ activeIsland.progress_percent }}%)
                </span>
                <span
                  v-if="fogShieldHoursLeft > 0"
                  class="px-1.5 py-0.5 rounded-full bg-emerald-100 text-[#059669] shrink-0"
                  title="Fog is paused without skipping your recall quizzes"
                >
                  🛡️ Paused {{ fogShieldHoursLeft }}h
                </span>
              </div>
            </div>
          </div>

          <!-- Overview Archipelago Stats Pill -->
          <div
            v-else
            class="storybook-pill px-3 py-1.5 inline-flex flex-wrap items-center gap-1.5 sm:gap-2.5 text-xs font-extrabold text-[#1E293B] min-w-0"
          >
            <span class="truncate">⛵ Archipelago</span>
            <span class="text-gray-300">|</span>
            <span class="text-[#059669]">{{ overviewTotals.count }} Islands</span>
            <span class="hidden sm:inline text-gray-300">|</span>
            <span class="hidden sm:inline">🏠 {{ overviewTotals.totalBuilt }}/{{ overviewTotals.totalUnits }} Units</span>
            <span v-if="overviewTotals.totalFog > 0" class="text-purple-700 bg-purple-50 px-1.5 py-0.5 rounded-full border border-purple-200">
              ☁️ {{ overviewTotals.totalFog }}
            </span>
          </div>

          <!-- Mobile / Tablet Expandable Tools Button -->
          <div class="relative lg:hidden shrink-0 ml-auto">
            <button
              type="button"
              @click="mobileToolsOpen = !mobileToolsOpen; audio.sfx.playClick()"
              class="storybook-pill px-2.5 py-1.5 text-xs font-extrabold text-[#1E293B] hover:border-[#10B981] inline-flex items-center gap-1 cursor-pointer"
              :aria-expanded="mobileToolsOpen"
              title="Island Actions & Controls"
            >
              <SlidersHorizontal class="w-3.5 h-3.5 text-[#10B981]" />
              <span class="hidden min-[420px]:inline">Tools</span>
              <ChevronDown
                class="w-3.5 h-3.5 text-gray-500 transition-transform"
                :class="{ 'rotate-180': mobileToolsOpen }"
              />
            </button>

            <div
              v-if="mobileToolsOpen"
              class="fixed inset-0 z-30"
              @click="mobileToolsOpen = false"
            ></div>

            <div
              v-if="mobileToolsOpen"
              class="absolute right-0 top-[calc(100%+8px)] w-56 rounded-2xl bg-white/95 backdrop-blur border-2 border-[#E2E8F0] shadow-xl p-2 z-40 flex flex-col gap-1"
            >
              <template v-if="activeIsland">
                <button
                  type="button"
                  @click="showBuildModal = true; mobileToolsOpen = false; audio.sfx.playClick()"
                  class="flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-xs font-extrabold bg-emerald-50 text-[#059669] hover:bg-emerald-100 cursor-pointer"
                >
                  <Hammer class="w-4 h-4" />
                  <span>Build &amp; Decorate</span>
                </button>

                <RouterLink
                  :to="`/topics/${activeIsland.id}`"
                  @click="audio.sfx.playClick(); mobileToolsOpen = false"
                  class="flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50"
                >
                  <MapIcon class="w-4 h-4 text-[#10B981]" />
                  <span>2D Quest Path</span>
                </RouterLink>

                <RouterLink
                  v-if="isOwner"
                  :to="`/topics/${activeIsland.id}/edit`"
                  @click="audio.sfx.playClick(); mobileToolsOpen = false"
                  class="flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50"
                >
                  <Pencil class="w-4 h-4 text-sky-600" />
                  <span>Visual Studio</span>
                </RouterLink>
              </template>

              <button
                type="button"
                @click="audio.toggleBgm()"
                class="flex items-center justify-between px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50 cursor-pointer"
              >
                <span class="flex items-center gap-2.5">
                  <Music class="w-4 h-4" :class="audio.bgmEnabled ? 'text-[#059669]' : 'text-gray-400'" />
                  <span>Island Music</span>
                </span>
                <span class="text-[11px] font-bold" :class="audio.bgmEnabled ? 'text-[#059669]' : 'text-gray-400'">
                  {{ audio.bgmEnabled ? 'On' : 'Off' }}
                </span>
              </button>

              <button
                v-if="audio.bgmEnabled && audio.bgmTracks.length > 1"
                type="button"
                @click="audio.nextBgmTrack()"
                class="flex items-center justify-between px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50 cursor-pointer"
              >
                <span class="flex items-center gap-2.5">
                  <SkipForward class="w-4 h-4 text-[#059669]" />
                  <span>Next Track</span>
                </span>
                <span class="text-[11px] font-bold text-gray-400 truncate max-w-[90px]">
                  {{ audio.currentBgmTrack?.title }}
                </span>
              </button>

              <div class="border-t border-slate-100 mt-0.5 pt-1.5 px-1 flex items-center justify-between gap-1">
                <button
                  type="button"
                  @click="handleZoomIn"
                  class="flex-1 py-1.5 rounded-xl bg-slate-50 hover:bg-slate-100 text-gray-700 flex items-center justify-center cursor-pointer"
                  title="Zoom In"
                >
                  <Plus class="w-3.5 h-3.5" />
                </button>
                <button
                  type="button"
                  @click="handleZoomOut"
                  class="flex-1 py-1.5 rounded-xl bg-slate-50 hover:bg-slate-100 text-gray-700 flex items-center justify-center cursor-pointer"
                  title="Zoom Out"
                >
                  <Minus class="w-3.5 h-3.5" />
                </button>
                <button
                  type="button"
                  @click="handleResetCamera"
                  class="flex-1 py-1.5 rounded-xl bg-slate-50 hover:bg-slate-100 text-gray-700 flex items-center justify-center cursor-pointer"
                  title="Reset Camera"
                >
                  <RotateCcw class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          </div>
        </div>

        <!-- Mobile-Only Compact Resource Strip (sits cleanly below header row) -->
        <div v-if="activeIsland" class="lg:hidden flex flex-wrap items-center gap-1.5">
          <div class="storybook-pill px-2 py-0.5 text-[11px] font-extrabold text-amber-800 inline-flex items-center gap-1" title="Island Wood">
            <span>🪵</span>
            <span>{{ activeIsland.island_wood }}</span>
          </div>
          <div class="storybook-pill px-2 py-0.5 text-[11px] font-extrabold text-slate-700 inline-flex items-center gap-1" title="Island Stone">
            <span>🪨</span>
            <span>{{ activeIsland.island_stone }}</span>
          </div>
          <div class="storybook-pill px-2 py-0.5 text-[11px] font-extrabold text-sky-700 inline-flex items-center gap-1" title="Island Shields (auto-clear Fog)">
            <span>🛡️</span>
            <span>{{ activeIsland.island_shields }}</span>
          </div>
          <div
            v-if="activeIsland.due_reviews_count > 0"
            class="storybook-pill px-2 py-0.5 text-[11px] font-extrabold text-purple-700 border-purple-300 bg-purple-50 inline-flex items-center gap-1"
            title="Foggy houses waiting for quick review"
          >
            <span>☁️</span>
            <span>{{ activeIsland.due_reviews_count }} Fog</span>
          </div>
        </div>
      </div>

      <!-- Desktop Right Cluster: Resources, Mode Switcher & Camera Controls -->
      <div class="hidden lg:flex pointer-events-auto flex-wrap items-center justify-end gap-2 shrink-0">
        <!-- Resource Pills when inside an island -->
        <template v-if="activeIsland">
          <div class="storybook-pill px-2.5 py-1 text-xs font-extrabold text-amber-800 inline-flex items-center gap-1" title="Island Wood">
            <span>🪵</span>
            <span>{{ activeIsland.island_wood }}</span>
          </div>
          <div class="storybook-pill px-2.5 py-1 text-xs font-extrabold text-slate-700 inline-flex items-center gap-1" title="Island Stone">
            <span>🪨</span>
            <span>{{ activeIsland.island_stone }}</span>
          </div>
          <div class="storybook-pill px-2.5 py-1 text-xs font-extrabold text-sky-700 inline-flex items-center gap-1" title="Island Shields (auto-clear Fog)">
            <span>🛡️</span>
            <span>{{ activeIsland.island_shields }}</span>
          </div>
          <div
            v-if="activeIsland.due_reviews_count > 0"
            class="storybook-pill px-2.5 py-1 text-xs font-extrabold text-purple-700 border-purple-300 bg-purple-50 inline-flex items-center gap-1"
            title="Foggy houses waiting for quick review"
          >
            <span>☁️</span>
            <span>{{ activeIsland.due_reviews_count }} Fog</span>
          </div>

          <button
            @click="showBuildModal = true; audio.sfx.playClick()"
            class="btn-3d btn-green px-3 py-1.5 text-xs"
            title="Build Landmarks & Free Island Decor"
          >
            <Hammer class="w-3.5 h-3.5" />
            <span>Build &amp; Decorate</span>
          </button>

          <RouterLink
            :to="`/topics/${activeIsland.id}`"
            @click="audio.sfx.playClick()"
            class="btn-3d btn-white px-3 py-1.5 text-xs"
            title="Switch to 2D Winding Quest Path"
          >
            <MapIcon class="w-3.5 h-3.5 text-[#10B981]" />
            <span>Quest Path</span>
          </RouterLink>

          <RouterLink
            v-if="isOwner"
            :to="`/topics/${activeIsland.id}/edit`"
            @click="audio.sfx.playClick()"
            class="btn-3d btn-white px-3 py-1.5 text-xs"
            title="Edit Topic & 3D Biome in Visual Studio"
          >
            <Pencil class="w-3.5 h-3.5 text-sky-600" />
            <span>Studio</span>
          </RouterLink>
        </template>

        <!-- Sound / Camera Controls -->
        <button
          @click="audio.toggleBgm()"
          class="storybook-pill p-1.5 text-xs cursor-pointer"
          :class="audio.bgmEnabled ? 'text-[#059669]' : 'text-gray-400'"
          :title="audio.bgmEnabled ? 'Mute Island BGM' : 'Play Island BGM'"
        >
          <Music class="w-4 h-4" />
        </button>

        <button
          v-if="audio.bgmEnabled && audio.bgmTracks.length > 1"
          @click="audio.nextBgmTrack()"
          class="storybook-pill p-1.5 text-xs text-[#059669] cursor-pointer"
          :title="`Next track (${audio.currentBgmTrack?.title ?? 'BGM'})`"
        >
          <SkipForward class="w-4 h-4" />
        </button>

        <div class="storybook-pill px-1.5 py-1 inline-flex items-center gap-1">
          <button
            @click="handleZoomIn"
            class="p-1 rounded-full hover:bg-gray-100 text-gray-600 cursor-pointer"
            title="Zoom In"
          >
            <Plus class="w-3.5 h-3.5" />
          </button>
          <button
            @click="handleZoomOut"
            class="p-1 rounded-full hover:bg-gray-100 text-gray-600 cursor-pointer"
            title="Zoom Out"
          >
            <Minus class="w-3.5 h-3.5" />
          </button>
          <button
            @click="handleResetCamera"
            class="p-1 rounded-full hover:bg-gray-100 text-gray-600 cursor-pointer"
            title="Reset Camera"
          >
            <RotateCcw class="w-3.5 h-3.5" />
          </button>
          <div
            class="w-6 h-6 rounded-full bg-slate-100 border border-slate-200 flex items-center justify-center text-sky-600"
            title="Compass orientation"
          >
            <Compass
              class="w-3.5 h-3.5 transition-transform duration-100"
              :style="{ transform: `rotate(${(-azimuthRad * 180) / Math.PI}deg)` }"
            />
          </div>
        </div>
      </div>
    </div>

    <!-- Mobile-Only Bottom-Left Expandable Camera Pill -->
    <div v-if="state && !placementDraft" class="lg:hidden fixed bottom-5 left-3 z-20">
      <div class="storybook-pill px-1.5 py-1 inline-flex items-center gap-1 shadow-md">
        <button
          type="button"
          @click="mobileCameraOpen = !mobileCameraOpen; audio.sfx.playClick()"
          class="w-7 h-7 rounded-full bg-slate-100 border border-slate-200 flex items-center justify-center text-sky-600 cursor-pointer"
          :title="mobileCameraOpen ? 'Collapse camera controls' : 'Expand camera controls'"
        >
          <X v-if="mobileCameraOpen" class="w-3.5 h-3.5 text-gray-600" />
          <Compass
            v-else
            class="w-3.5 h-3.5 transition-transform duration-100"
            :style="{ transform: `rotate(${(-azimuthRad * 180) / Math.PI}deg)` }"
          />
        </button>

        <template v-if="mobileCameraOpen">
          <button
            type="button"
            @click="handleZoomIn"
            class="p-1.5 rounded-full hover:bg-gray-100 text-gray-700 cursor-pointer"
            title="Zoom In"
          >
            <Plus class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            @click="handleZoomOut"
            class="p-1.5 rounded-full hover:bg-gray-100 text-gray-700 cursor-pointer"
            title="Zoom Out"
          >
            <Minus class="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            @click="handleResetCamera"
            class="p-1.5 rounded-full hover:bg-gray-100 text-gray-700 cursor-pointer"
            title="Reset Camera"
          >
            <RotateCcw class="w-3.5 h-3.5" />
          </button>
        </template>
      </div>
    </div>

    <!-- Subtle Toast Feedback Banner -->
    <Transition name="fade">
      <div
        v-if="toastMsg"
        class="fixed bottom-20 left-1/2 -translate-x-1/2 z-40 px-4 py-2.5 rounded-2xl border-2 shadow-lg text-xs sm:text-sm font-extrabold"
        :class="
          toastKind === 'error'
            ? 'bg-rose-50 border-rose-300 text-rose-800'
            : 'bg-white border-emerald-300 text-[#1E293B]'
        "
      >
        {{ toastMsg }}
      </div>
    </Transition>

    <!-- Modals -->
    <UnitBuildingModal
      v-if="activeIsland && activeUnit"
      :island="activeIsland"
      :unit="activeUnit"
      :is-owner="isOwner"
      @close="selectedUnitId = null"
      @upgraded="handleUnitUpgraded"
      @open-review="handleOpenReviewFromUnit"
      @clear-fog-shield="handleClearFogWithShield"
      @simulated="handleSimulatedFog"
      @start-move="handleStartMoveUnit"
      @ask-sprout="handleAskSprout"
    />

    <FogReviewModal
      v-if="activeIsland && reviewUnit"
      :island="activeIsland"
      :unit="reviewUnit"
      @close="reviewUnitId = null"
      @cleared="handleReviewCleared"
      @clear-fog-shield="handleClearFogWithShield"
      @ask-sprout="handleAskSprout"
    />

    <BuildDecorModal
      v-if="activeIsland && showBuildModal"
      :island="activeIsland"
      :is-owner="isOwner"
      :initial-tab="savedBuildTab"
      @close="showBuildModal = false; savedBuildTab = 'landmarks'"
      @start-place="handleStartPlaceFromCatalog"
      @delete-structure="handleDeleteStructure"
      @delete-decor="handleDeleteDecor"
    />

    <DecorativeStructureModal
      v-if="activeIsland && activeStructure"
      :structure="activeStructure"
      :biome="activeIsland.biome"
      @close="selectedStructureId = null"
      @move="handleStartMoveStructure"
      @delete="handleDeleteStructure"
    />

    <!-- Unified Sprout AI Tutor when inside an island -->
    <AiTutorBubble
      v-if="activeIsland && auth.canUseAi"
      :topic-id="activeIsland.id"
      :topic-title="activeIsland.title"
      :unit-id="tutorUnit?.id ?? null"
      :unit-title="tutorUnit?.title ?? null"
      bottom-offset-class="bottom-5 sm:bottom-6"
    />
  </div>
</template>
