<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { X, Hammer, Trees, Settings2, Plus, Move, Trash2, Compass } from 'lucide-vue-next';
import AssetPreview3D from './AssetPreview3D.vue';
import { apiRequest } from '../../api/client';
import { useAudioStore } from '../../stores/audio';
import {
  DECOR_CATALOG,
  type DecorCatalogItem,
} from '../../three/modelLibrary';
import type {
  IslandDecorItem,
  IslandStructureDto,
  IslandTopicDto,
  IslandUnitDto,
  PlacementModeDraft,
  StructureCatalogResponse,
} from '../../types';

const props = defineProps<{
  island: IslandTopicDto;
  isOwner: boolean;
  initialTab?: 'landmarks' | 'landscape' | 'nature' | 'manage';
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'start-place', draft: PlacementModeDraft): void;
  (e: 'delete-structure', id: string): void;
  (e: 'delete-decor', decor: IslandDecorItem): void;
}>();

const router = useRouter();
const audio = useAudioStore();

const tab = ref<'landmarks' | 'landscape' | 'nature' | 'manage'>(props.initialTab ?? 'landmarks');
const catalog = ref<StructureCatalogResponse | null>(null);
const loading = ref(true);

const selectedBuiltin = ref('gazebo');
const selectedCustomModelId = ref<string | null>(null);
const landmarkTitle = ref('Scholarly Pavilion');
const landmarkNotes = ref('');
const selectedLandscapeType = ref('road_straight');
const selectedLandscapeScale = ref(1.0);

const roadCatalogItems = computed(() => DECOR_CATALOG.filter((d) => d.category === 'roads'));
const waterCatalogItems = computed(() => DECOR_CATALOG.filter((d) => d.category === 'water'));
const stairCatalogItems = computed(() => DECOR_CATALOG.filter((d) => d.category === 'stairs'));
const natureCatalogItems = computed(() =>
  DECOR_CATALOG.filter((d) => d.category === 'foliage' || d.category === 'props'),
);

const activeLandscapeItem = computed<DecorCatalogItem>(
  () =>
    DECOR_CATALOG.find((d) => d.asset_type === selectedLandscapeType.value) ??
    roadCatalogItems.value[0] ??
    DECOR_CATALOG[0],
);

function decorMeta(assetType: string): DecorCatalogItem {
  return (
    DECOR_CATALOG.find((d) => d.asset_type === assetType) ?? {
      asset_type: assetType,
      category: 'props',
      name: assetType.replace(/_/g, ' '),
      description: '',
      icon: '🌿',
    }
  );
}

const selectedModelObj = computed(() =>
  catalog.value?.custom_models.find((m) => m.id === selectedCustomModelId.value) ?? null,
);

const selectedBuiltinObj = computed(() =>
  catalog.value?.built_in.find((b) => b.building_type === selectedBuiltin.value) ?? null,
);

const currentCost = computed(() => {
  if (selectedModelObj.value) {
    return { wood: selectedModelObj.value.wood_cost, stone: selectedModelObj.value.stone_cost };
  }
  return {
    wood: selectedBuiltinObj.value?.wood_cost ?? 20,
    stone: selectedBuiltinObj.value?.stone_cost ?? 5,
  };
});

const canAfford = computed(
  () =>
    props.island.island_wood >= currentCost.value.wood &&
    props.island.island_stone >= currentCost.value.stone,
);

onMounted(async () => {
  try {
    catalog.value = await apiRequest<StructureCatalogResponse>('/structures/catalog');
  } finally {
    loading.value = false;
  }
});

function startPlaceLandmark() {
  if (!canAfford.value || !landmarkTitle.value.trim()) return;
  audio.sfx.playClick();
  emit('start-place', {
    mode: 'create-structure',
    title: landmarkTitle.value.trim(),
    summary_content: landmarkNotes.value.trim(),
    building_type: selectedBuiltin.value,
    custom_model_id: selectedModelObj.value?.id ?? null,
    custom_model_url: selectedModelObj.value?.model_url ?? null,
    custom_model_scale: selectedModelObj.value?.scale ?? null,
    custom_model_y_offset: selectedModelObj.value?.y_offset ?? null,
    wood_cost: currentCost.value.wood,
    stone_cost: currentCost.value.stone,
  });
}

function startPlaceLandscape() {
  audio.sfx.playClick();
  const item = activeLandscapeItem.value;
  emit('start-place', {
    mode: 'create-decor',
    asset_type: item.asset_type,
    title: item.name,
    scale: selectedLandscapeScale.value,
    rotation_y: 0,
    snap_to_grid: Boolean(item.modularTile),
    continuous: Boolean(item.modularTile),
    source_tab: 'landscape',
  });
}

function startPlaceDecor(assetType: string, name: string) {
  audio.sfx.playClick();
  emit('start-place', {
    mode: 'create-decor',
    asset_type: assetType,
    title: name,
    scale: 1.0,
    rotation_y: 0,
    source_tab: 'nature',
  });
}

function startMoveUnit(unit: IslandUnitDto) {
  audio.sfx.playClick();
  emit('start-place', { mode: 'move-unit', unit });
}

function startMoveStructure(structure: IslandStructureDto) {
  audio.sfx.playClick();
  emit('start-place', { mode: 'move-structure', structure });
}

function startMoveDecor(decor: IslandDecorItem) {
  audio.sfx.playClick();
  const meta = DECOR_CATALOG.find((d) => d.asset_type === decor.asset_type);
  emit('start-place', {
    mode: 'move-decor',
    decor,
    title: meta?.name ?? decor.asset_type,
    rotation_y: decor.rotation_y,
  });
}
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4" @click.self="emit('close')">
    <div class="card-chunky w-full max-w-3xl max-h-[88vh] flex flex-col overflow-hidden">
      <div class="p-4 sm:p-5 border-b-2 border-[#E2E8F0] flex items-center justify-between gap-3">
        <div>
          <h2 class="font-display text-xl font-bold text-[#1E293B]">🏗️ Island Builder & Catalogue</h2>
          <p class="text-xs font-bold text-gray-500">
            {{ island.title }} · 🪵 {{ island.island_wood }} Wood · 🪨 {{ island.island_stone }} Stone
          </p>
        </div>
        <button @click="emit('close')" class="p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer">
          <X class="w-5 h-5" />
        </button>
      </div>

      <!-- Tabs + Studio Shortcut -->
      <div class="px-4 sm:px-5 pt-3 border-b-2 border-[#E2E8F0] flex flex-wrap items-center justify-between gap-2 bg-[#F8FAFC]">
        <div class="flex flex-wrap gap-1.5 sm:gap-2">
          <button
            @click="tab = 'landmarks'"
            class="px-3 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer"
            :class="tab === 'landmarks' ? 'bg-white border-[#E2E8F0] text-[#059669]' : 'bg-transparent border-transparent text-gray-500'"
          >
            <Hammer class="w-3.5 h-3.5 inline mr-1" />
            Landmarks
          </button>
          <button
            @click="tab = 'landscape'"
            class="px-3 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer"
            :class="tab === 'landscape' ? 'bg-white border-[#E2E8F0] text-[#059669]' : 'bg-transparent border-transparent text-gray-500'"
          >
            <Compass class="w-3.5 h-3.5 inline mr-1" />
            Roads, Water &amp; Stairs
          </button>
          <button
            @click="tab = 'nature'"
            class="px-3 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer"
            :class="tab === 'nature' ? 'bg-white border-[#E2E8F0] text-[#059669]' : 'bg-transparent border-transparent text-gray-500'"
          >
            <Trees class="w-3.5 h-3.5 inline mr-1" />
            Nature &amp; Props (Free)
          </button>
          <button
            @click="tab = 'manage'"
            class="px-3 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer"
            :class="tab === 'manage' ? 'bg-white border-[#E2E8F0] text-[#059669]' : 'bg-transparent border-transparent text-gray-500'"
          >
            <Settings2 class="w-3.5 h-3.5 inline mr-1" />
            Manage ({{ island.units.length + island.structures.length + island.decor.length }})
          </button>
        </div>

        <button
          v-if="isOwner"
          @click="emit('close'); router.push(`/topics/${island.id}/edit`)"
          class="mb-2 btn-3d btn-blue px-3 py-1.5 text-[11px]"
        >
          <Plus class="w-3.5 h-3.5" />
          Add Unit in Studio
        </button>
      </div>

      <div class="flex-1 overflow-y-auto p-4 sm:p-5">
        <!-- LANDMARKS TAB -->
        <div v-if="tab === 'landmarks'" class="grid grid-cols-1 md:grid-cols-2 gap-5">
          <div class="space-y-3">
            <AssetPreview3D
              :building-type="selectedBuiltin"
              :custom-model-url="selectedModelObj?.model_url"
              :custom-model-scale="selectedModelObj?.scale"
              :custom-model-y-offset="selectedModelObj?.y_offset"
              :biome="island.biome"
              :title="landmarkTitle"
            />
            <div>
              <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Landmark Name</label>
              <input
                v-model="landmarkTitle"
                type="text"
                class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] font-bold text-sm"
              />
            </div>
            <div>
              <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Note / Plaque (Optional)</label>
              <input
                v-model="landmarkNotes"
                type="text"
                placeholder="e.g., Built after mastering Unit 1"
                class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] font-semibold text-sm"
              />
            </div>
            <button
              :disabled="!canAfford || !landmarkTitle.trim()"
              @click="startPlaceLandmark"
              class="btn-3d btn-green w-full py-3 text-xs"
            >
              📍 Place on Island (🪵 {{ currentCost.wood }} · 🪨 {{ currentCost.stone }})
            </button>
          </div>

          <div class="space-y-3 max-h-[420px] overflow-y-auto pr-1">
            <div v-if="loading" class="text-sm font-bold text-gray-400">Loading catalogue...</div>
            <template v-else-if="catalog">
              <div v-if="catalog.custom_models.length > 0" class="space-y-2">
                <div class="text-xs font-extrabold uppercase tracking-wider text-purple-700">
                  Admin Custom 3D Models
                </div>
                <button
                  v-for="m in catalog.custom_models"
                  :key="m.id"
                  @click="selectedCustomModelId = m.id; landmarkTitle = m.name"
                  class="w-full text-left p-3 rounded-2xl border-2 transition-all cursor-pointer"
                  :class="
                    selectedCustomModelId === m.id
                      ? 'border-[#10B981] bg-emerald-50'
                      : 'border-[#E2E8F0] hover:border-gray-300'
                  "
                >
                  <div class="flex items-center justify-between font-bold text-sm">
                    <span>{{ m.name }}</span>
                    <span class="text-xs font-extrabold text-amber-700">🪵 {{ m.wood_cost }} · 🪨 {{ m.stone_cost }}</span>
                  </div>
                  <p v-if="m.description" class="text-xs text-gray-500 mt-0.5">{{ m.description }}</p>
                </button>
              </div>

              <div class="text-xs font-extrabold uppercase tracking-wider text-gray-500">
                Built-in Blueprints
              </div>
              <button
                v-for="bp in catalog.built_in"
                :key="bp.building_type"
                @click="selectedCustomModelId = null; selectedBuiltin = bp.building_type; landmarkTitle = bp.name"
                class="w-full text-left p-3 rounded-2xl border-2 transition-all cursor-pointer"
                :class="
                  !selectedCustomModelId && selectedBuiltin === bp.building_type
                    ? 'border-[#10B981] bg-emerald-50'
                    : 'border-[#E2E8F0] hover:border-gray-300'
                "
              >
                <div class="flex items-center justify-between font-bold text-sm">
                  <span>{{ bp.name }}</span>
                  <span class="text-xs font-extrabold text-amber-700">🪵 {{ bp.wood_cost }} · 🪨 {{ bp.stone_cost }}</span>
                </div>
                <p class="text-xs text-gray-500 mt-0.5">{{ bp.description }}</p>
              </button>
            </template>
          </div>
        </div>

        <!-- ROADS, WATER & STAIRS TAB -->
        <div v-else-if="tab === 'landscape'" class="grid grid-cols-1 md:grid-cols-2 gap-5">
          <div class="space-y-3">
            <AssetPreview3D
              building-type="hut"
              :decor-asset-type="selectedLandscapeType"
              :biome="island.biome"
              :title="activeLandscapeItem.name"
            />
            <div class="space-y-1">
              <div class="flex items-center justify-between gap-2">
                <h3 class="font-display text-base font-bold text-[#1E293B]">
                  {{ activeLandscapeItem.icon }} {{ activeLandscapeItem.name }}
                </h3>
                <span class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#059669] text-[10px] font-extrabold">FREE</span>
              </div>
              <p class="text-xs text-gray-500">{{ activeLandscapeItem.description }}</p>
            </div>

            <div class="flex flex-wrap items-center gap-1.5">
              <span class="text-xs font-extrabold uppercase text-gray-500 mr-1">Size:</span>
              <button
                v-for="preset in [0.75, 1.0, 1.35, 1.75]"
                :key="preset"
                type="button"
                @click="selectedLandscapeScale = preset"
                class="px-2.5 py-1 rounded-full text-xs font-extrabold border-2 cursor-pointer transition-colors"
                :class="
                  Math.abs(selectedLandscapeScale - preset) < 0.01
                    ? 'border-[#10B981] bg-emerald-50 text-[#059669]'
                    : 'border-[#E2E8F0] bg-white text-gray-600 hover:border-gray-300'
                "
              >
                {{ preset }}×
              </button>
            </div>

            <div class="rounded-xl border border-amber-200 bg-amber-50 px-3 py-2 text-[11px] font-semibold text-amber-900">
              <template v-if="activeLandscapeItem.modularTile">
                ⊞ <strong>Grid Snap</strong> &amp; <strong>Chain Placing</strong> start ON so you can lay tiles cleanly. Press <strong>R</strong> to rotate 90°.
              </template>
              <template v-else-if="activeLandscapeItem.category === 'water'">
                💧 Place ponds, lakes &amp; waterfalls anywhere on {{ island.title }} — you can even add bridges or lily pads on top!
              </template>
              <template v-else-if="activeLandscapeItem.category === 'stairs'">
                🪜 Concrete stairs can be placed right up against hillsides and rear cliff edges. Press <strong>R</strong> to align direction.
              </template>
              <template v-else>
                ⭕ Place plazas as town hubs, then connect cobble roads up to the curb ring.
              </template>
            </div>

            <button
              type="button"
              @click="startPlaceLandscape"
              class="btn-3d btn-green w-full py-3 text-xs"
            >
              📍 Place Free on Island
            </button>
          </div>

          <div class="space-y-3 max-h-[420px] overflow-y-auto pr-1">
            <div class="text-xs font-extrabold uppercase tracking-wider text-gray-500">
              🛣️ Roads &amp; Plazas (Free)
            </div>
            <button
              v-for="item in roadCatalogItems"
              :key="item.asset_type"
              type="button"
              @click="selectedLandscapeType = item.asset_type; audio.sfx.playSelect()"
              class="w-full text-left p-3 rounded-2xl border-2 transition-all cursor-pointer"
              :class="
                selectedLandscapeType === item.asset_type
                  ? 'border-[#10B981] bg-emerald-50'
                  : 'border-[#E2E8F0] hover:border-gray-300'
              "
            >
              <div class="flex items-center justify-between font-bold text-sm">
                <span>{{ item.icon }} {{ item.name }}</span>
                <span class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#059669] text-[10px] font-extrabold">FREE</span>
              </div>
              <p class="text-xs text-gray-500 mt-0.5">{{ item.description }}</p>
            </button>

            <div class="text-xs font-extrabold uppercase tracking-wider text-gray-500 pt-1">
              💧 Bodies of Water (Free)
            </div>
            <button
              v-for="item in waterCatalogItems"
              :key="item.asset_type"
              type="button"
              @click="selectedLandscapeType = item.asset_type; audio.sfx.playSelect()"
              class="w-full text-left p-3 rounded-2xl border-2 transition-all cursor-pointer"
              :class="
                selectedLandscapeType === item.asset_type
                  ? 'border-[#10B981] bg-emerald-50'
                  : 'border-[#E2E8F0] hover:border-gray-300'
              "
            >
              <div class="flex items-center justify-between font-bold text-sm">
                <span>{{ item.icon }} {{ item.name }}</span>
                <span class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#059669] text-[10px] font-extrabold">FREE</span>
              </div>
              <p class="text-xs text-gray-500 mt-0.5">{{ item.description }}</p>
            </button>

            <div class="text-xs font-extrabold uppercase tracking-wider text-gray-500 pt-1">
              🪜 Concrete Stairs (Blender Modeled · Free)
            </div>
            <button
              v-for="item in stairCatalogItems"
              :key="item.asset_type"
              type="button"
              @click="selectedLandscapeType = item.asset_type; audio.sfx.playSelect()"
              class="w-full text-left p-3 rounded-2xl border-2 transition-all cursor-pointer"
              :class="
                selectedLandscapeType === item.asset_type
                  ? 'border-[#10B981] bg-emerald-50'
                  : 'border-[#E2E8F0] hover:border-gray-300'
              "
            >
              <div class="flex items-center justify-between font-bold text-sm">
                <span>{{ item.icon }} {{ item.name }}</span>
                <span class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#059669] text-[10px] font-extrabold">FREE</span>
              </div>
              <p class="text-xs text-gray-500 mt-0.5">{{ item.description }}</p>
            </button>
          </div>
        </div>

        <!-- NATURE & PROPS TAB -->
        <div v-else-if="tab === 'nature'" class="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 gap-3">
          <div
            v-for="item in natureCatalogItems"
            :key="item.asset_type"
            class="p-3.5 rounded-2xl border-2 border-[#E2E8F0] bg-white flex flex-col justify-between gap-2"
          >
            <div>
              <div class="flex items-center justify-between">
                <span class="text-xl">{{ item.icon }}</span>
                <span class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#059669] text-[10px] font-extrabold">FREE</span>
              </div>
              <div class="font-display font-bold text-sm text-[#1E293B] mt-1">{{ item.name }}</div>
              <div class="text-xs text-gray-500">{{ item.description }}</div>
            </div>
            <button @click="startPlaceDecor(item.asset_type, item.name)" class="btn-3d btn-white w-full py-2 text-xs">
              🌿 Place
            </button>
          </div>
        </div>

        <!-- MANAGE TAB -->
        <div v-else class="space-y-4">
          <div class="space-y-2">
            <h4 class="text-xs font-extrabold uppercase tracking-wider text-gray-500">Learning Unit Houses</h4>
            <div
              v-for="u in island.units"
              :key="u.id"
              class="p-3 rounded-2xl border-2 border-[#E2E8F0] flex items-center justify-between gap-3"
            >
              <div>
                <div class="font-bold text-sm">{{ u.title }}</div>
                <div class="text-xs text-gray-500">Status: {{ u.status }} · Lv.{{ u.upgrade_level }}</div>
              </div>
              <button @click="startMoveUnit(u)" class="btn-3d btn-white px-3 py-1.5 text-xs">
                <Move class="w-3.5 h-3.5" />
                Move
              </button>
            </div>
          </div>

          <div v-if="island.structures.length > 0" class="space-y-2">
            <h4 class="text-xs font-extrabold uppercase tracking-wider text-gray-500">Scenic Landmarks</h4>
            <div
              v-for="st in island.structures"
              :key="st.id"
              class="p-3 rounded-2xl border-2 border-[#E2E8F0] flex items-center justify-between gap-3"
            >
              <div>
                <div class="font-bold text-sm">🏛️ {{ st.title }}</div>
                <div class="text-xs text-gray-500">Refunds 🪵 {{ st.wood_cost }} · 🪨 {{ st.stone_cost }}</div>
              </div>
              <div class="flex gap-2">
                <button @click="startMoveStructure(st)" class="btn-3d btn-white px-3 py-1.5 text-xs">
                  <Move class="w-3.5 h-3.5" />
                  Move
                </button>
                <button @click="emit('delete-structure', st.id)" class="btn-3d btn-red px-3 py-1.5 text-xs">
                  <Trash2 class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
          </div>

          <div v-if="island.decor.length > 0" class="space-y-2">
            <h4 class="text-xs font-extrabold uppercase tracking-wider text-gray-500">Nature & Props ({{ island.decor.length }})</h4>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
              <div
                v-for="d in island.decor"
                :key="d.id"
                class="p-2.5 rounded-xl border border-[#E2E8F0] flex items-center justify-between gap-2 text-xs font-bold"
              >
                <span class="truncate">
                  {{ decorMeta(d.asset_type).icon }} {{ decorMeta(d.asset_type).name }}
                  <span v-if="Math.abs(d.scale - 1.0) > 0.05" class="text-[10px] text-gray-500">
                    ({{ d.scale.toFixed(2) }}×)
                  </span>
                </span>
                <div class="flex gap-1 shrink-0">
                  <button @click="startMoveDecor(d)" class="px-2 py-1 rounded-lg bg-gray-100 hover:bg-gray-200 cursor-pointer">📍</button>
                  <button @click="emit('delete-decor', d)" class="px-2 py-1 rounded-lg bg-rose-50 text-rose-600 hover:bg-rose-100 cursor-pointer">🗑️</button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
