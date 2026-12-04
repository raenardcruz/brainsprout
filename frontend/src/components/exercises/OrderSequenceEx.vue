<script setup lang="ts">
import { ref, watch } from 'vue';
import { ArrowUp, ArrowDown } from 'lucide-vue-next';
import type { OrderSequenceExercise } from '../../types';
import { useAudioStore } from '../../stores/audio';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';

const props = defineProps<{
  exercise: OrderSequenceExercise;
  checked: boolean;
}>();

const emit = defineEmits<{
  (e: 'update', items: string[]): void;
}>();

const audio = useAudioStore();
const ordered = ref<string[]>([]);

watch(
  () => props.exercise.id,
  () => {
    const copy = [...props.exercise.items];
    // Ensure initial presentation isn't trivially already sorted when >1 item
    copy.sort(() => Math.random() - 0.5);
    if (copy.length > 1 && copy.every((v, i) => v === props.exercise.items[i])) {
      [copy[0], copy[1]] = [copy[1], copy[0]];
    }
    ordered.value = copy;
    emit('update', copy);
  },
  { immediate: true },
);

function move(idx: number, delta: -1 | 1) {
  if (props.checked) return;
  const target = idx + delta;
  if (target < 0 || target >= ordered.value.length) return;
  audio.sfx.playSelect();
  const next = [...ordered.value];
  [next[idx], next[target]] = [next[target], next[idx]];
  ordered.value = next;
  emit('update', next);
}
</script>

<template>
  <div class="space-y-4">
    <h2 class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]">{{ exercise.prompt }}</h2>
    <MediaAttachmentView v-if="exercise.media" :media="exercise.media" />
    <p class="text-xs font-bold text-gray-500">
      Arrange the steps from first (top) to last (bottom).
    </p>

    <div class="space-y-2.5">
      <div
        v-for="(item, idx) in ordered"
        :key="item"
        class="p-3 sm:p-3.5 rounded-2xl border-2 border-b-4 flex items-center justify-between gap-2.5 sm:gap-3 transition-all"
        :class="[
          checked && item === exercise.items[idx]
            ? 'border-[#10B981] bg-green-50 text-[#065F46]'
            : checked
            ? 'border-[#EF4444] bg-rose-50 text-rose-800'
            : 'border-[#E2E8F0] bg-white',
        ]"
      >
        <div class="flex items-center gap-2.5 sm:gap-3 min-w-0">
          <span class="w-7 h-7 rounded-xl bg-gray-100 text-gray-600 font-extrabold text-xs flex items-center justify-center shrink-0">
            {{ idx + 1 }}
          </span>
          <span class="font-bold text-sm sm:text-base break-words min-w-0">{{ item }}</span>
        </div>

        <div v-if="!checked" class="flex items-center gap-1 shrink-0">
          <button
            type="button"
            :disabled="idx === 0"
            @click="move(idx, -1)"
            class="p-2 rounded-xl border border-gray-200 hover:bg-gray-100 disabled:opacity-30 cursor-pointer"
          >
            <ArrowUp class="w-4 h-4" />
          </button>
          <button
            type="button"
            :disabled="idx === ordered.length - 1"
            @click="move(idx, 1)"
            class="p-2 rounded-xl border border-gray-200 hover:bg-gray-100 disabled:opacity-30 cursor-pointer"
          >
            <ArrowDown class="w-4 h-4" />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
