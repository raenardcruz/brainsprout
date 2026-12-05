<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRouter } from 'vue-router';
import { X, Lock, CheckCircle2, Play, RotateCcw, ArrowUpCircle, CloudFog, Shield, Move, Sparkles } from 'lucide-vue-next';
import AssetPreview3D from './AssetPreview3D.vue';
import { apiRequest } from '../../api/client';
import { useAudioStore } from '../../stores/audio';
import { upgradeTierMeta } from '../../three/modelLibrary';
import type { IslandTopicDto, IslandUnitDto, UpgradeUnitResponse } from '../../types';

const props = defineProps<{
  island: IslandTopicDto;
  unit: IslandUnitDto;
  isOwner: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'upgraded', res: UpgradeUnitResponse): void;
  (e: 'open-review', unit: IslandUnitDto): void;
  (e: 'clear-fog-shield', unit: IslandUnitDto): void;
  (e: 'simulated', msg: string): void;
  (e: 'start-move', unit: IslandUnitDto): void;
  (e: 'ask-sprout', unit: IslandUnitDto): void;
}>();

const router = useRouter();
const audio = useAudioStore();

const upgrading = ref(false);
const busy = ref(false);
const errorMsg = ref('');

const progressPct = computed(() => {
  if (!props.unit.levels_total) return 0;
  return Math.round((props.unit.levels_completed / props.unit.levels_total) * 100);
});

const nextTier = computed(() =>
  upgradeTierMeta(props.unit.building_type, (props.unit.upgrade_level || 0) + 1),
);

function startLevel(levelId: string) {
  audio.sfx.playClick();
  emit('close');
  router.push(`/topics/${props.island.id}/play/${levelId}?from=island`);
}

async function handleUpgrade() {
  if (!nextTier.value || upgrading.value) return;
  upgrading.value = true;
  errorMsg.value = '';
  try {
    const res = await apiRequest<UpgradeUnitResponse>(
      `/topics/${props.island.id}/units/${props.unit.id}/upgrade`,
      { method: 'POST' },
    );
    audio.sfx.playBuild();
    emit('upgraded', res);
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Could not upgrade building';
  } finally {
    upgrading.value = false;
  }
}

async function handleSimulateFog() {
  busy.value = true;
  errorMsg.value = '';
  try {
    await apiRequest(`/topics/${props.island.id}/units/${props.unit.id}/simulate-fog`, {
      method: 'POST',
    });
    audio.sfx.playSimulateFog();
    emit('simulated', `Fog of Forgetting rolled onto "${props.unit.title}"!`);
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Could not simulate fog';
  } finally {
    busy.value = false;
  }
}

function rewardBadge(type: string, amount: number): string {
  if (type === 'stone') return `+${amount} 🪨 Stone`;
  if (type === 'shield') return `+${amount} 🛡️ Shield`;
  return `+${amount} 🪵 Wood`;
}
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-2.5 sm:p-4" @click.self="emit('close')">
    <div class="card-chunky w-full max-w-2xl max-h-[92dvh] sm:max-h-[88vh] flex flex-col overflow-hidden">
      <!-- Header -->
      <div class="px-3.5 py-2.5 sm:p-5 border-b-2 border-[#E2E8F0] flex items-start justify-between gap-2 sm:gap-3">
        <div class="min-w-0">
          <div class="flex flex-wrap items-center gap-1.5 sm:gap-2 text-[11px] sm:text-xs font-extrabold uppercase tracking-wider text-gray-500">
            <span>🏠 Unit {{ unit.order_index }} · {{ island.title }}</span>
            <span v-if="unit.status === 'built'" class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#059669]">
              ✓ Mastered
            </span>
          </div>
          <h2 class="font-display text-lg sm:text-2xl font-bold text-[#1E293B] leading-tight mt-0.5">{{ unit.title }}</h2>
          <p v-if="unit.description" class="hidden sm:block text-sm font-semibold text-gray-500 mt-1">{{ unit.description }}</p>
        </div>
        <button @click="emit('close')" class="p-1.5 sm:p-2 -mr-1 -mt-0.5 sm:m-0 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer shrink-0">
          <X class="w-5 h-5" />
        </button>
      </div>

      <!-- Scrollable Body -->
      <div class="flex-1 overflow-y-auto p-3.5 sm:p-5 space-y-3.5 sm:space-y-5">
        <p v-if="unit.description" class="sm:hidden text-xs font-semibold text-gray-500 leading-relaxed">
          {{ unit.description }}
        </p>
        <!-- Progress Bar -->
        <div class="p-3.5 rounded-2xl bg-[#F8FAFC] border-2 border-[#E2E8F0] space-y-2">
          <div class="flex items-center justify-between text-xs font-extrabold text-gray-600">
            <span>Unit Progress</span>
            <span>{{ unit.levels_completed }} / {{ unit.levels_total }} Levels Completed</span>
          </div>
          <div class="h-3 rounded-full bg-gray-200 overflow-hidden">
            <div class="h-full rounded-full bg-[#10B981] transition-all duration-300" :style="{ width: `${progressPct}%` }" />
          </div>
        </div>

        <!-- 3D Building Architecture Upgrade Panel -->
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 items-center p-4 rounded-2xl bg-gradient-to-br from-white to-amber-50/40 border-2 border-[#E2E8F0]">
          <AssetPreview3D
            :building-type="nextTier ? nextTier.modelKey : unit.building_type"
            :biome="island.biome"
            :title="nextTier ? nextTier.name : unit.title"
          />
          <div class="space-y-3">
            <div class="flex items-center justify-between">
              <span class="font-display font-bold text-[#1E293B]">🏰 Architecture</span>
              <span class="px-2.5 py-0.5 rounded-full bg-amber-100 text-amber-800 text-xs font-extrabold">
                Lv {{ unit.upgrade_level || 0 }}/3
              </span>
            </div>
            <template v-if="nextTier">
              <div class="text-xs font-bold text-gray-600">Next Tier: {{ nextTier.name }}</div>
              <div class="flex items-center gap-3 text-xs font-extrabold">
                <span :class="island.island_wood < nextTier.woodCost ? 'text-rose-600' : 'text-amber-800'">
                  🪵 {{ nextTier.woodCost }} Wood
                </span>
                <span :class="island.island_stone < nextTier.stoneCost ? 'text-rose-600' : 'text-slate-700'">
                  🪨 {{ nextTier.stoneCost }} Stone
                </span>
              </div>
              <button
                @click="handleUpgrade"
                :disabled="upgrading || unit.status === 'locked' || island.island_wood < nextTier.woodCost || island.island_stone < nextTier.stoneCost"
                class="btn-3d btn-gold w-full py-2.5 text-xs"
              >
                <ArrowUpCircle class="w-4 h-4" />
                {{
                  upgrading
                    ? 'Upgrading...'
                    : unit.status === 'locked'
                      ? 'Unlock Unit First'
                      : island.island_wood < nextTier.woodCost || island.island_stone < nextTier.stoneCost
                        ? `Need ${nextTier.woodCost} Wood, ${nextTier.stoneCost} Stone`
                        : `Upgrade to Lv ${(unit.upgrade_level || 0) + 1}`
                }}
              </button>
            </template>
            <div v-else class="p-2.5 rounded-xl bg-emerald-50 border border-emerald-200 text-xs font-extrabold text-[#059669]">
              ✨ Maximum Architectural Tier Reached (Lv 3)!
            </div>
          </div>
        </div>

        <!-- Fog Banner -->
        <div
          v-if="unit.is_foggy"
          class="p-4 rounded-2xl bg-purple-50 border-2 border-purple-200 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
        >
          <div>
            <div class="font-extrabold text-sm text-purple-900 flex items-center gap-1.5">
              <CloudFog class="w-4 h-4 text-purple-600" />
              Fog of Forgetting Active
            </div>
            <div class="text-xs font-semibold text-purple-700 mt-0.5">
              {{ Math.round(unit.overdue_hours) }}h overdue · Clear it with a quick recall quiz, or use 1 Shield to pause Fog for 48h.
            </div>
          </div>
          <div class="flex flex-wrap gap-2 shrink-0">
            <button
              v-if="island.island_shields > 0"
              @click="emit('clear-fog-shield', unit)"
              class="btn-3d btn-green px-3 py-2 text-xs"
              title="Pause Fog across this island for 48 hours without skipping your recall quiz"
            >
              <Shield class="w-3.5 h-3.5" />
              Pause Fog 48h ({{ island.island_shields }})
            </button>
            <button @click="emit('open-review', unit)" class="btn-3d btn-purple px-3 py-2 text-xs">
              Clear via Quiz
            </button>
          </div>
        </div>

        <!-- Levels List -->
        <div class="space-y-2.5">
          <div class="flex items-center justify-between">
            <h3 class="font-display text-base font-bold text-[#1E293B]">Unit Levels</h3>
            <RouterLink
              v-if="isOwner"
              :to="`/topics/${island.id}/edit`"
              class="text-xs font-extrabold text-[#0EA5E9] hover:underline"
            >
              ✏️ Edit Levels in Studio
            </RouterLink>
          </div>

          <div
            v-for="lv in unit.levels"
            :key="lv.id"
            class="p-3.5 rounded-2xl border-2 flex flex-col sm:flex-row sm:items-center justify-between gap-3 transition-all"
            :class="
              !lv.unlocked
                ? 'bg-gray-50 border-gray-200 opacity-75'
                : lv.completed
                  ? 'bg-emerald-50/50 border-[#10B981]/40'
                  : 'bg-white border-[#E2E8F0]'
            "
          >
            <div class="min-w-0 space-y-1">
              <div class="flex flex-wrap items-center gap-1.5 text-[11px] font-extrabold">
                <span
                  class="px-2 py-0.5 rounded-full uppercase"
                  :class="{
                    'bg-emerald-100 text-[#059669]': lv.difficulty === 'easy',
                    'bg-amber-100 text-amber-800': lv.difficulty === 'medium',
                    'bg-rose-100 text-rose-700': lv.difficulty === 'hard',
                  }"
                >
                  {{ lv.difficulty }}
                </span>
                <span class="px-2 py-0.5 rounded-full bg-sky-100 text-sky-700">
                  {{ rewardBadge(lv.reward_type, lv.reward_amount) }}
                  <template v-if="lv.island_reward_claimed"> · Claimed ✓</template>
                </span>
                <span v-if="lv.attempts > 0" class="px-2 py-0.5 rounded-full bg-amber-50 text-amber-700">
                  Best: {{ Math.round(lv.best_accuracy * 100) || lv.best_score }}%
                </span>
              </div>
              <div class="font-display font-bold text-[#1E293B] flex items-center gap-1.5">
                <Lock v-if="!lv.unlocked" class="w-4 h-4 text-gray-400 shrink-0" />
                <CheckCircle2 v-else-if="lv.completed" class="w-4 h-4 text-[#10B981] shrink-0" />
                <span>Level {{ lv.order_index }}: {{ lv.title }}</span>
              </div>
              <div v-if="lv.subtitle" class="text-xs font-semibold text-gray-500">{{ lv.subtitle }}</div>
            </div>

            <button
              v-if="!lv.unlocked"
              disabled
              class="btn-3d btn-white px-4 py-2 text-xs shrink-0"
            >
              <Lock class="w-3.5 h-3.5" />
              Locked
            </button>
            <button
              v-else
              @click="startLevel(lv.id)"
              class="btn-3d px-4 py-2 text-xs shrink-0"
              :class="lv.completed ? 'btn-white' : 'btn-green'"
            >
              <RotateCcw v-if="lv.completed" class="w-3.5 h-3.5" />
              <Play v-else class="w-3.5 h-3.5" />
              {{ lv.completed ? 'Replay' : 'Start Level' }}
            </button>
          </div>
        </div>

        <p v-if="errorMsg" class="text-xs font-bold text-rose-600">⚠️ {{ errorMsg }}</p>
      </div>

      <!-- Footer -->
      <div class="px-3 py-2 sm:p-4 border-t-2 border-[#E2E8F0] bg-[#F8FAFC] flex items-center justify-between gap-2">
        <div class="flex items-center gap-1.5 sm:gap-2 w-full sm:w-auto flex-wrap sm:flex-nowrap">
          <button
            @click="emit('start-move', unit)"
            class="btn-3d btn-white flex-1 sm:flex-none justify-center px-2 py-1.5 sm:px-3 sm:py-2 text-[11px] sm:text-xs whitespace-nowrap"
          >
            <Move class="w-3.5 h-3.5 shrink-0" />
            <span class="sm:hidden">Move</span>
            <span class="hidden sm:inline">Move Building</span>
          </button>
          <button
            v-if="unit.status === 'built' && !unit.is_foggy"
            :disabled="busy"
            @click="handleSimulateFog"
            class="btn-3d btn-purple flex-1 sm:flex-none justify-center px-2 py-1.5 sm:px-3 sm:py-2 text-[11px] sm:text-xs whitespace-nowrap"
            title="Test Fog of Forgetting on this house"
          >
            <CloudFog class="w-3.5 h-3.5 shrink-0" />
            <span class="sm:hidden">Test Fog</span>
            <span class="hidden sm:inline">Simulate Fog</span>
          </button>
          <button
            @click="emit('ask-sprout', unit)"
            class="btn-3d btn-blue flex-1 sm:flex-none justify-center px-2 py-1.5 sm:px-3 sm:py-2 text-[11px] sm:text-xs whitespace-nowrap"
          >
            <Sparkles class="w-3.5 h-3.5 shrink-0" />
            Ask Sprout
          </button>
        </div>
        <button @click="emit('close')" class="hidden sm:inline-flex btn-3d btn-white px-4 py-2 text-xs shrink-0">Close</button>
      </div>
    </div>
  </div>
</template>
