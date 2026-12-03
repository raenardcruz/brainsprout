<script setup lang="ts">
import { CheckCircle2, AlertTriangle } from 'lucide-vue-next';
import SproutMascot from '../SproutMascot.vue';

defineProps<{
  visible: boolean;
  isCorrect: boolean;
  explanation: string;
  misconceptionNote?: string;
  buttonLabel?: string;
  title?: string;
  cozyMode?: boolean;
}>();

const emit = defineEmits<{
  (e: 'continue'): void;
}>();
</script>

<template>
  <div
    v-if="visible"
    class="fixed bottom-0 inset-x-0 z-40 border-t-2 p-4 sm:p-6 shadow-2xl transition-transform"
    :class="
      isCorrect
        ? 'bg-[#D1FAE5] border-[#10B981] text-[#065F46]'
        : cozyMode
        ? 'bg-[#FEF3C7] border-[#F59E0B] text-[#92400E]'
        : 'bg-[#FEE2E2] border-[#EF4444] text-[#991B1B]'
    "
  >
    <div class="max-w-3xl mx-auto flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div class="flex items-start gap-3">
        <SproutMascot :mood="isCorrect ? 'happy' : 'encouraging'" :size="54" class="shrink-0 hidden sm:block" />
        <div class="space-y-1">
          <div class="flex items-center gap-2 font-display text-xl font-bold">
            <CheckCircle2 v-if="isCorrect" class="w-6 h-6 text-[#10B981]" />
            <AlertTriangle v-else class="w-6 h-6" :class="cozyMode ? 'text-[#D97706]' : 'text-[#EF4444]'" />
            <span>
              {{
                title ||
                (isCorrect
                  ? 'Awesome!'
                  : cozyMode
                  ? "Good try — let's see why:"
                  : 'Not quite — here is why:')
              }}
            </span>
          </div>
          <p class="text-sm font-bold leading-snug">{{ explanation }}</p>
          <p
            v-if="misconceptionNote"
            class="text-xs font-semibold opacity-90"
          >
            <strong>Watch out:</strong> {{ misconceptionNote }}
          </p>
        </div>
      </div>

      <button
        @click="emit('continue')"
        class="btn-3d px-8 py-3 text-sm shrink-0 w-full sm:w-auto"
        :class="isCorrect ? 'btn-green' : cozyMode ? 'btn-gold' : 'btn-red'"
      >
        {{ buttonLabel || 'Continue' }}
      </button>
    </div>
  </div>
</template>
