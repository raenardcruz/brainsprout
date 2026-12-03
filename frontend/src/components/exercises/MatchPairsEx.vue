<script setup lang="ts">
import { ref, watch } from 'vue';
import type { MatchPairsExercise } from '../../types';
import { useAudioStore } from '../../stores/audio';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';

const props = defineProps<{
  exercise: MatchPairsExercise;
  checked: boolean;
}>();

const emit = defineEmits<{
  (e: 'completed', hadMistake: boolean): void;
}>();

const audio = useAudioStore();

const leftItems = ref<{ idx: number; text: string }[]>([]);
const rightItems = ref<{ idx: number; text: string }[]>([]);
const selectedLeft = ref<number | null>(null);
const selectedRight = ref<number | null>(null);
const matchedIndices = ref<Set<number>>(new Set());
const wrongFlash = ref(false);
const mistakeCount = ref(0);

watch(
  () => props.exercise.id,
  () => {
    const indexed = props.exercise.pairs.map((p, idx) => ({ idx, left: p.left, right: p.right }));
    leftItems.value = indexed
      .map((p) => ({ idx: p.idx, text: p.left }))
      .sort(() => Math.random() - 0.5);
    rightItems.value = indexed
      .map((p) => ({ idx: p.idx, text: p.right }))
      .sort(() => Math.random() - 0.5);
    selectedLeft.value = null;
    selectedRight.value = null;
    matchedIndices.value = new Set();
    wrongFlash.value = false;
    mistakeCount.value = 0;
  },
  { immediate: true },
);

function tryMatch() {
  if (selectedLeft.value === null || selectedRight.value === null) return;
  if (selectedLeft.value === selectedRight.value) {
    audio.sfx.playMatch();
    const next = new Set(matchedIndices.value);
    next.add(selectedLeft.value);
    matchedIndices.value = next;
    selectedLeft.value = null;
    selectedRight.value = null;

    if (next.size === props.exercise.pairs.length) {
      // Allow 1 accidental slip-up without failing the whole matching card
      emit('completed', mistakeCount.value >= 2);
    }
  } else {
    audio.sfx.playWrong();
    mistakeCount.value += 1;
    wrongFlash.value = true;
    setTimeout(() => {
      wrongFlash.value = false;
      selectedLeft.value = null;
      selectedRight.value = null;
    }, 450);
  }
}

function pickLeft(idx: number) {
  if (props.checked || matchedIndices.value.has(idx) || wrongFlash.value) return;
  audio.sfx.playSelect();
  selectedLeft.value = idx;
  tryMatch();
}

function pickRight(idx: number) {
  if (props.checked || matchedIndices.value.has(idx) || wrongFlash.value) return;
  audio.sfx.playSelect();
  selectedRight.value = idx;
  tryMatch();
}
</script>

<template>
  <div class="space-y-4">
    <h2 class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]">{{ exercise.prompt }}</h2>
    <MediaAttachmentView v-if="exercise.media" :media="exercise.media" />
    <p class="text-xs font-bold text-gray-500">
      <span v-if="wrongFlash" class="text-amber-700">Almost! Try another match.</span>
      <span v-else>Tap a card on the left, then its matching partner on the right.</span>
    </p>

    <div class="grid grid-cols-2 gap-2.5 sm:gap-4">
      <div class="space-y-2.5 sm:space-y-3 min-w-0">
        <button
          v-for="item in leftItems"
          :key="'L' + item.idx"
          type="button"
          :disabled="matchedIndices.has(item.idx)"
          @click="pickLeft(item.idx)"
          class="w-full p-3 sm:p-3.5 rounded-2xl border-2 border-b-4 font-bold text-xs sm:text-sm text-left transition-all cursor-pointer break-words"
          :class="[
            matchedIndices.has(item.idx)
              ? 'border-[#10B981]/40 bg-green-50 text-[#059669] opacity-55 cursor-default'
              : wrongFlash && selectedLeft === item.idx
              ? 'border-[#EF4444] bg-rose-50 text-rose-700 animate-shake'
              : selectedLeft === item.idx
              ? 'border-[#0EA5E9] bg-sky-50 text-sky-900'
              : 'border-[#E2E8F0] bg-white hover:bg-gray-50',
          ]"
        >
          {{ item.text }}
        </button>
      </div>

      <div class="space-y-2.5 sm:space-y-3 min-w-0">
        <button
          v-for="item in rightItems"
          :key="'R' + item.idx"
          type="button"
          :disabled="matchedIndices.has(item.idx)"
          @click="pickRight(item.idx)"
          class="w-full p-3 sm:p-3.5 rounded-2xl border-2 border-b-4 font-bold text-xs sm:text-sm text-left transition-all cursor-pointer break-words"
          :class="[
            matchedIndices.has(item.idx)
              ? 'border-[#10B981]/40 bg-green-50 text-[#059669] opacity-55 cursor-default'
              : wrongFlash && selectedRight === item.idx
              ? 'border-[#EF4444] bg-rose-50 text-rose-700 animate-shake'
              : selectedRight === item.idx
              ? 'border-[#0EA5E9] bg-sky-50 text-sky-900'
              : 'border-[#E2E8F0] bg-white hover:bg-gray-50',
          ]"
        >
          {{ item.text }}
        </button>
      </div>
    </div>
  </div>
</template>
