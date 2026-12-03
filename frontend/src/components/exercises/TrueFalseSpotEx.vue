<script setup lang="ts">
import { CheckCircle2, XCircle } from 'lucide-vue-next';
import type { TrueFalseSpotExercise } from '../../types';
import { useAudioStore } from '../../stores/audio';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';

const props = defineProps<{
  exercise: TrueFalseSpotExercise;
  selected: boolean | null;
  checked: boolean;
}>();

const emit = defineEmits<{
  (e: 'select', val: boolean): void;
}>();

const audio = useAudioStore();

function choose(val: boolean) {
  if (props.checked) return;
  audio.sfx.playSelect();
  emit('select', val);
}
</script>

<template>
  <div class="space-y-5">
    <h2 class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]">{{ exercise.prompt }}</h2>
    <MediaAttachmentView v-if="exercise.media" :media="exercise.media" />

    <div class="card-chunky p-4 sm:p-6 text-base sm:text-lg font-bold text-[#1E293B] leading-relaxed bg-amber-50/40">
      “{{ exercise.statement }}”

      <div
        v-if="checked && !exercise.is_true && exercise.flawed_segment"
        class="mt-4 pt-3 border-t border-amber-200 text-sm space-y-1"
      >
        <div class="text-rose-600 font-extrabold">
          Flawed part: <span class="underline">{{ exercise.flawed_segment }}</span>
        </div>
        <div v-if="exercise.correction" class="text-[#059669] font-extrabold">
          Correction: {{ exercise.correction }}
        </div>
      </div>
    </div>

    <div class="grid grid-cols-2 gap-3 sm:gap-4">
      <button
        type="button"
        :disabled="checked"
        @click="choose(true)"
        class="p-4 sm:p-5 rounded-2xl border-2 border-b-4 font-extrabold text-base sm:text-lg flex items-center justify-center gap-2 transition-all cursor-pointer"
        :class="[
          checked && exercise.is_true
            ? 'border-[#10B981] bg-green-50 text-[#065F46]'
            : checked && selected === true && !exercise.is_true
            ? 'border-[#EF4444] bg-rose-50 text-rose-700 animate-shake'
            : selected === true
            ? 'border-[#0EA5E9] bg-sky-50 text-sky-900'
            : 'border-[#E2E8F0] bg-white hover:bg-gray-50',
        ]"
      >
        <CheckCircle2 class="w-6 h-6" />
        True
      </button>

      <button
        type="button"
        :disabled="checked"
        @click="choose(false)"
        class="p-4 sm:p-5 rounded-2xl border-2 border-b-4 font-extrabold text-base sm:text-lg flex items-center justify-center gap-2 transition-all cursor-pointer"
        :class="[
          checked && !exercise.is_true
            ? 'border-[#10B981] bg-green-50 text-[#065F46]'
            : checked && selected === false && exercise.is_true
            ? 'border-[#EF4444] bg-rose-50 text-rose-700 animate-shake'
            : selected === false
            ? 'border-[#0EA5E9] bg-sky-50 text-sky-900'
            : 'border-[#E2E8F0] bg-white hover:bg-gray-50',
        ]"
      >
        <XCircle class="w-6 h-6" />
        False
      </button>
    </div>
  </div>
</template>
