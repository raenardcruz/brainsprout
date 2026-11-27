<script setup lang="ts">
import { Star, Lock, Check, Crown, Dumbbell, BookOpen, RefreshCw, Loader2, ImageIcon } from 'lucide-vue-next';
import type { LevelDto, UnitDto } from '../types';

withDefaults(
  defineProps<{
    units: UnitDto[];
    canRetry?: boolean;
  }>(),
  {
    canRetry: true,
  },
);

const emit = defineEmits<{
  (e: 'play', level: LevelDto): void;
  (e: 'retry-unit', unitId: string): void;
}>();

const unitThemes: Record<string, { bg: string; border: string; node: string; nodeBorder: string }> = {
  green: { bg: 'bg-[#58CC02]', border: 'border-[#46A302]', node: 'bg-[#58CC02]', nodeBorder: 'border-[#46A302]' },
  blue: { bg: 'bg-[#1CB0F6]', border: 'border-[#1899D6]', node: 'bg-[#1CB0F6]', nodeBorder: 'border-[#1899D6]' },
  purple: { bg: 'bg-[#CE82FF]', border: 'border-[#A652DE]', node: 'bg-[#CE82FF]', nodeBorder: 'border-[#A652DE]' },
  gold: { bg: 'bg-[#FFC800]', border: 'border-[#D9A700]', node: 'bg-[#FFC800]', nodeBorder: 'border-[#D9A700]' },
  coral: { bg: 'bg-[#FF6B6B]', border: 'border-[#D94A4A]', node: 'bg-[#FF6B6B]', nodeBorder: 'border-[#D94A4A]' },
};

function themeFor(name: string) {
  return unitThemes[name] || unitThemes.green;
}

// Iconic Duolingo S-curve horizontal offset per node index
function nodeOffset(idx: number): string {
  const offsets = [0, -52, -72, -32, 32, 72, 52];
  const px = offsets[idx % offsets.length];
  return `${px}px`;
}

function isNextActive(units: UnitDto[], level: LevelDto): boolean {
  for (const u of units) {
    for (const l of u.levels) {
      if (l.unlocked && !l.completed) {
        return l.id === level.id;
      }
    }
  }
  return false;
}
</script>

<template>
  <div class="space-y-10 pb-16">
    <section v-for="unit in units" :key="unit.id" class="space-y-8">
      <!-- Unit Header Banner -->
      <div
        class="rounded-3xl p-4 sm:p-5 text-white border-b-4 shadow-sm flex flex-col sm:flex-row sm:items-center justify-between gap-3 sm:gap-4"
        :class="[themeFor(unit.color_theme).bg, themeFor(unit.color_theme).border]"
      >
        <div>
          <div class="text-xs font-extrabold uppercase tracking-wider opacity-90">
            Unit {{ unit.order_index }}
          </div>
          <h2 class="font-display text-xl sm:text-2xl font-bold">{{ unit.title }}</h2>
          <p class="text-sm font-semibold opacity-95 mt-0.5">{{ unit.description }}</p>
        </div>

        <div class="shrink-0">
          <span
            v-if="unit.generation_status === 'generating' || unit.generation_status === 'pending'"
            class="inline-flex items-center gap-2 px-3.5 py-2 rounded-2xl bg-black/20 text-xs font-extrabold"
          >
            <Loader2 class="w-4 h-4 animate-spin" />
            Generating in background...
          </span>
          <button
            v-else-if="unit.generation_status === 'failed' && canRetry"
            @click="emit('retry-unit', unit.id)"
            class="btn-3d btn-white px-4 py-2 text-xs"
          >
            <RefreshCw class="w-3.5 h-3.5" />
            Retry Unit
          </button>
          <span
            v-else-if="unit.generation_status === 'failed'"
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-2xl bg-black/20 text-xs font-extrabold"
          >
            Generation failed
          </span>
          <span
            v-else
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-2xl bg-white/20 text-xs font-extrabold"
          >
            <Check class="w-4 h-4" />
            Ready
          </span>
        </div>
      </div>

      <p
        v-if="unit.generation_status === 'failed' && unit.generation_error"
        class="text-xs font-bold text-rose-600 bg-rose-50 border border-rose-200 rounded-2xl px-4 py-2.5"
      >
        {{ unit.generation_error }}
      </p>

      <!-- Winding Path Nodes -->
      <div class="flex flex-col items-center gap-7 py-2 overflow-x-hidden">
        <div
          v-for="(level, lIdx) in unit.levels"
          :key="level.id"
          class="winding-node flex flex-col items-center relative"
          :style="{ '--node-offset': nodeOffset(lIdx) }"
        >
          <!-- Floating START popover for current active node -->
          <div
            v-if="isNextActive(units, level)"
            class="mb-2 px-3.5 py-1 rounded-xl bg-white border-2 border-[#58CC02] text-[#46A302] font-extrabold text-xs uppercase tracking-wider shadow-sm animate-bounce"
          >
            Start
          </div>

          <button
            :disabled="!level.unlocked"
            @click="emit('play', level)"
            class="w-20 h-20 rounded-full flex items-center justify-center relative transition-transform border-b-[6px] cursor-pointer disabled:cursor-not-allowed"
            :class="[
              level.completed
                ? 'bg-[#FFC800] border-[#D9A700] text-[#4A3800] hover:scale-105'
                : level.unlocked
                ? `${themeFor(unit.color_theme).node} ${themeFor(unit.color_theme).nodeBorder} text-white animate-node-pulse hover:scale-105`
                : 'bg-[#E5E5E5] border-[#CFCFCF] text-gray-400',
            ]"
            :title="level.title"
          >
            <Crown v-if="level.level_type === 'boss_review' && level.unlocked" class="w-8 h-8" />
            <Dumbbell v-else-if="level.level_type === 'practice' && level.unlocked" class="w-8 h-8" />
            <Check v-else-if="level.completed" class="w-8 h-8 stroke-[3]" />
            <BookOpen v-else-if="level.unlocked" class="w-8 h-8" />
            <Lock v-else class="w-7 h-7" />

            <!-- Image ready badge -->
            <span
              v-if="level.needs_image && level.image_status === 'ready'"
              class="absolute -top-1 -right-1 w-6 h-6 rounded-full bg-white border-2 border-[#1CB0F6] flex items-center justify-center text-[#1CB0F6]"
              title="Includes custom AI illustration"
            >
              <ImageIcon class="w-3.5 h-3.5" />
            </span>
          </button>

          <!-- Stars + Label -->
          <div class="mt-2 text-center max-w-[170px]">
            <div v-if="level.completed" class="flex items-center justify-center gap-0.5 mb-0.5">
              <Star
                v-for="s in 3"
                :key="s"
                class="w-3.5 h-3.5"
                :class="s <= level.stars ? 'fill-[#FFC800] text-[#D9A700]' : 'text-gray-300'"
              />
            </div>
            <div class="text-sm font-extrabold text-[#3C3C3C] leading-tight">
              {{ level.title }}
            </div>
            <div v-if="level.best_score > 0" class="text-[11px] font-bold text-gray-400">
              Best: {{ level.best_score }} pts
            </div>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.winding-node {
  transform: translateX(calc(var(--node-offset, 0px) * 0.55));
}

@media (min-width: 640px) {
  .winding-node {
    transform: translateX(var(--node-offset, 0px));
  }
}
</style>
