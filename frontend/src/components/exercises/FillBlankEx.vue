<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import type { FillBlankExercise } from '../../types';
import { useAudioStore } from '../../stores/audio';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';

const props = defineProps<{
  exercise: FillBlankExercise;
  checked: boolean;
}>();

const emit = defineEmits<{
  (e: 'update', answers: (string | null)[]): void;
}>();

const audio = useAudioStore();

const blankCount = computed(() => Math.max(1, props.exercise.correct_answers.length));
const filled = ref<(string | null)[]>([]);
const shuffledBank = ref<string[]>([]);

watch(
  () => props.exercise.id,
  () => {
    filled.value = Array(blankCount.value).fill(null);
    shuffledBank.value = [...props.exercise.word_bank].sort(() => Math.random() - 0.5);
    emit('update', filled.value);
  },
  { immediate: true },
);

function pickWord(word: string) {
  if (props.checked) return;
  const emptyIdx = filled.value.findIndex((v) => v === null);
  if (emptyIdx === -1) return;
  audio.sfx.playSelect();
  const next = [...filled.value];
  next[emptyIdx] = word;
  filled.value = next;
  emit('update', next);
}

function clearSlot(idx: number) {
  if (props.checked) return;
  if (!filled.value[idx]) return;
  audio.sfx.playClick();
  const next = [...filled.value];
  next[idx] = null;
  filled.value = next;
  emit('update', next);
}

function isWordUsed(word: string): boolean {
  const usedCount = filled.value.filter((w) => w === word).length;
  const totalCount = props.exercise.word_bank.filter((w) => w === word).length;
  return usedCount >= totalCount;
}
</script>

<template>
  <div class="space-y-5 sm:space-y-6">
    <h2 class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]">{{ exercise.prompt }}</h2>
    <MediaAttachmentView v-if="exercise.media" :media="exercise.media" />

    <!-- Sentence with interactive blanks -->
    <div class="card-chunky p-4 sm:p-6 text-base sm:text-lg font-bold leading-loose flex flex-wrap items-center gap-2">
      <template v-for="(part, idx) in exercise.sentence_parts" :key="idx">
        <span>{{ part }}</span>
        <button
          v-if="idx < blankCount"
          type="button"
          :disabled="checked"
          @click="clearSlot(idx)"
          class="min-w-[90px] sm:min-w-[110px] max-w-full px-3 py-1 rounded-xl border-2 border-b-4 text-sm sm:text-base font-extrabold transition-all cursor-pointer"
          :class="[
            checked &&
            filled[idx]?.trim().toLowerCase() ===
              exercise.correct_answers[idx]?.trim().toLowerCase()
              ? 'border-[#10B981] bg-green-50 text-[#065F46]'
              : checked
              ? 'border-[#EF4444] bg-rose-50 text-rose-700'
              : filled[idx]
              ? 'border-[#0EA5E9] bg-sky-50 text-sky-900'
              : 'border-dashed border-gray-300 bg-gray-50 text-gray-400',
          ]"
        >
          {{ filled[idx] || '______' }}
        </button>
      </template>
    </div>

    <!-- Word Bank -->
    <div>
      <div class="text-xs font-extrabold uppercase tracking-wide text-gray-400 mb-2">
        Tap words to fill the blanks
      </div>
      <div class="flex flex-wrap gap-2.5">
        <button
          v-for="(word, wIdx) in shuffledBank"
          :key="wIdx"
          type="button"
          :disabled="checked || isWordUsed(word)"
          @click="pickWord(word)"
          class="btn-3d btn-white px-4 py-2.5 text-sm normal-case"
        >
          {{ word }}
        </button>
      </div>
    </div>
  </div>
</template>
