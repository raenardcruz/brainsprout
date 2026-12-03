<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue';
import type { MultipleChoiceExercise } from '../../types';
import { useAudioStore } from '../../stores/audio';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';

const props = defineProps<{
  exercise: MultipleChoiceExercise;
  selectedIndex: number | null;
  checked: boolean;
}>();

const emit = defineEmits<{
  (e: 'select', index: number): void;
}>();

const audio = useAudioStore();

function pick(idx: number) {
  if (props.checked) return;
  audio.sfx.playSelect();
  emit('select', idx);
}

function onKey(e: KeyboardEvent) {
  if (props.checked) return;
  const num = Number(e.key);
  if (num >= 1 && num <= props.exercise.options.length) {
    pick(num - 1);
  }
}

onMounted(() => window.addEventListener('keydown', onKey));
onUnmounted(() => window.removeEventListener('keydown', onKey));
</script>

<template>
  <div class="space-y-4">
    <h2 class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]">{{ exercise.prompt }}</h2>
    <MediaAttachmentView v-if="exercise.media" :media="exercise.media" />
    <p v-if="exercise.hint && !checked" class="text-xs font-bold text-sky-600">
      Hint: {{ exercise.hint }}
    </p>

    <div class="space-y-3">
      <button
        v-for="(option, idx) in exercise.options"
        :key="idx"
        type="button"
        :disabled="checked"
        @click="pick(idx)"
        class="w-full text-left p-3.5 sm:p-4 rounded-2xl border-2 border-b-4 transition-all flex items-center gap-3 sm:gap-3.5 cursor-pointer disabled:cursor-default"
        :class="[
          checked && idx === exercise.correct_index
            ? 'border-[#10B981] bg-green-50 text-[#065F46]'
            : checked && idx === selectedIndex && idx !== exercise.correct_index
            ? 'border-[#EF4444] bg-rose-50 text-rose-800 animate-shake'
            : selectedIndex === idx
            ? 'border-[#0EA5E9] bg-sky-50 text-sky-900'
            : 'border-[#E2E8F0] bg-white hover:bg-gray-50',
        ]"
      >
        <span
          class="w-8 h-8 rounded-xl border-2 flex items-center justify-center font-extrabold text-sm shrink-0"
          :class="
            selectedIndex === idx
              ? 'border-[#0EA5E9] bg-[#0EA5E9] text-white'
              : 'border-[#E2E8F0] text-gray-500'
          "
        >
          {{ idx + 1 }}
        </span>
        <span class="font-bold text-sm sm:text-base min-w-0 break-words">{{ option }}</span>
      </button>
    </div>
  </div>
</template>
