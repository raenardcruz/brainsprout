<script setup lang="ts">
import { Lightbulb, Sparkles, ImageIcon, RefreshCw } from 'lucide-vue-next';
import ContentBlockRenderer from '../blocks/ContentBlockRenderer.vue';
import type { ConceptCard } from '../../types';

withDefaults(
  defineProps<{
    card: ConceptCard;
    imageUrl?: string | null;
    imageStatus?: string;
    showImageBlock?: boolean;
    generatingImage?: boolean;
    canGenerateImage?: boolean;
  }>(),
  {
    canGenerateImage: true,
  },
);

const emit = defineEmits<{
  (e: 'generate-image'): void;
}>();
</script>

<template>
  <div class="space-y-5">
    <!-- Optional selective level illustration -->
    <div v-if="showImageBlock" class="rounded-3xl overflow-hidden border-2 border-[#E2E8F0] bg-white">
      <div v-if="imageUrl" class="relative">
        <img
          :src="imageUrl"
          :alt="card.title"
          class="w-full max-h-64 object-cover bg-amber-50"
        />
        <span class="absolute bottom-2 right-2 px-2.5 py-1 rounded-full bg-black/55 text-white text-[11px] font-bold">
          Cached AI Visual
        </span>
      </div>
      <div
        v-else-if="imageStatus === 'pending' || generatingImage"
        class="h-44 flex flex-col items-center justify-center bg-sky-50 text-sky-600 gap-2 animate-pulse"
      >
        <ImageIcon class="w-8 h-8" />
        <span class="text-xs font-extrabold uppercase tracking-wide">
          Generating educational visual...
        </span>
      </div>
      <div
        v-else-if="imageStatus === 'failed' && canGenerateImage"
        class="p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 bg-amber-50 text-amber-800 text-xs font-bold"
      >
        <span>Visual couldn't be generated automatically.</span>
        <button @click="emit('generate-image')" class="btn-3d btn-white px-3 py-1.5 text-xs shrink-0 self-start sm:self-auto">
          <RefreshCw class="w-3.5 h-3.5" />
          Retry Visual
        </button>
      </div>
    </div>

    <div class="card-chunky p-4 sm:p-6 space-y-4">
      <div class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-sky-100 text-sky-700 text-xs font-extrabold uppercase tracking-wider">
        <Sparkles class="w-3.5 h-3.5" />
        Core Concept
      </div>

      <h2 class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]">{{ card.title }}</h2>

      <ContentBlockRenderer v-if="card.blocks && card.blocks.length > 0" :blocks="card.blocks" />

      <template v-else>
        <p class="text-base font-semibold text-gray-700 leading-relaxed whitespace-pre-line">
          {{ card.body }}
        </p>

        <div class="p-4 rounded-2xl bg-green-50 border-2 border-[#10B981]/40">
          <div class="text-xs font-extrabold uppercase tracking-wider text-[#059669] mb-1">
            Key Takeaway
          </div>
          <div class="font-bold text-[#065F46]">{{ card.key_takeaway }}</div>
        </div>

        <div
          v-if="card.mnemonic"
          class="p-4 rounded-2xl bg-amber-50 border-2 border-amber-200 flex items-start gap-3"
        >
          <Lightbulb class="w-5 h-5 text-amber-600 shrink-0 mt-0.5" />
          <div>
            <div class="text-xs font-extrabold uppercase tracking-wider text-amber-700">
              Memory Hook
            </div>
            <div class="text-sm font-bold text-amber-900 mt-0.5">{{ card.mnemonic }}</div>
          </div>
        </div>

        <div
          v-if="card.example"
          class="p-4 rounded-2xl bg-slate-50 border-2 border-slate-200 text-xs sm:text-sm font-mono text-slate-800 whitespace-pre-wrap overflow-x-auto break-words"
        >
          <div class="font-sans text-[11px] font-extrabold uppercase tracking-wider text-slate-500 mb-1">
            Example
          </div>
          {{ card.example }}
        </div>
      </template>
    </div>
  </div>
</template>
