<script setup lang="ts">
import { ref, watch } from 'vue';
import {
  X,
  Sparkles,
  Check,
  RefreshCw,
  ArrowLeft,
  Layers,
  BookOpen,
  SlidersHorizontal,
  PlusCircle,
  Pencil,
} from 'lucide-vue-next';
import { useTopicsStore } from '../stores/topics';
import { useAudioStore } from '../stores/audio';
import type { SuggestTopicImprovementResponse } from '../types';

const props = defineProps<{
  open: boolean;
  topicId: string;
  topicTitle: string;
  topicEmoji?: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'applied', summary: string): void;
}>();

const topicsStore = useTopicsStore();
const audio = useAudioStore();

const prompt = ref('');
const refinePrompt = ref('');
const suggesting = ref(false);
const applying = ref(false);
const errorMsg = ref('');
const suggestion = ref<SuggestTopicImprovementResponse | null>(null);
const history = ref<{ role: string; content: string }[]>([]);

const quickPrompts = [
  'Make explanations clearer and add practical examples',
  'Add more hands-on exercises to strengthen practice',
  'Add a new unit covering advanced or next-step concepts',
  'Refine the title, description, learning goal, and tags',
];

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      prompt.value = '';
      refinePrompt.value = '';
      errorMsg.value = '';
      suggestion.value = null;
      history.value = [];
      suggesting.value = false;
      applying.value = false;
    }
  },
);

async function requestSuggestion(isRefinement = false) {
  const text = (isRefinement ? refinePrompt.value : prompt.value).trim();
  if (!text || suggesting.value || applying.value) return;

  suggesting.value = true;
  errorMsg.value = '';
  try {
    const res = await topicsStore.suggestTopicImprovement(props.topicId, {
      prompt: text,
      history: history.value,
      previous_proposal: isRefinement ? suggestion.value?.proposal ?? null : null,
    });
    history.value.push({ role: 'user', content: text });
    history.value.push({ role: 'assistant', content: res.proposal.summary });
    suggestion.value = res;
    if (isRefinement) {
      refinePrompt.value = '';
    }
    audio.sfx.playSelect();
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value =
      err instanceof Error ? err.message : 'Failed to generate improvement suggestion';
  } finally {
    suggesting.value = false;
  }
}

async function confirmAndApply() {
  if (!suggestion.value || applying.value || suggesting.value) return;
  applying.value = true;
  errorMsg.value = '';
  try {
    const res = await topicsStore.applyTopicImprovement(
      props.topicId,
      suggestion.value.proposal,
    );
    audio.sfx.playCorrect(1);
    emit('applied', res.summary);
    emit('close');
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value =
      err instanceof Error ? err.message : 'Failed to apply improvement';
  } finally {
    applying.value = false;
  }
}

function resetToPrompt() {
  suggestion.value = null;
  refinePrompt.value = '';
  errorMsg.value = '';
  history.value = [];
  audio.sfx.playClick();
}

function scopeBadgeClass(scope: string): string {
  if (scope === 'topic') return 'bg-violet-100 text-violet-700 border-violet-200';
  if (scope === 'unit') return 'bg-sky-100 text-sky-700 border-sky-200';
  return 'bg-emerald-100 text-emerald-700 border-emerald-200';
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4"
  >
    <div class="card-chunky w-full max-w-2xl max-h-[88vh] flex flex-col overflow-hidden">
      <!-- Header -->
      <div class="p-4 sm:p-5 border-b-2 border-[#E2E8F0] flex items-center justify-between gap-3">
        <div class="flex items-center gap-2.5 min-w-0">
          <div class="w-10 h-10 rounded-2xl bg-violet-100 text-violet-600 flex items-center justify-center shrink-0">
            <Sparkles class="w-5 h-5" />
          </div>
          <div class="min-w-0">
            <h3 class="font-display text-lg font-bold leading-tight">
              Improve Topic with AI
            </h3>
            <p class="text-xs font-bold text-gray-500 truncate">
              <span v-if="topicEmoji" class="mr-1">{{ topicEmoji }}</span>{{ topicTitle }}
            </p>
          </div>
        </div>
        <button
          @click="emit('close')"
          :disabled="applying"
          class="p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer shrink-0"
        >
          <X class="w-5 h-5" />
        </button>
      </div>

      <!-- Body -->
      <div class="flex-1 overflow-y-auto p-4 sm:p-5 space-y-4">
        <div
          v-if="errorMsg"
          class="p-3 rounded-2xl bg-rose-50 border-2 border-rose-200 text-rose-700 text-xs font-bold"
        >
          {{ errorMsg }}
        </div>

        <!-- Step 1: Owner Prompt -->
        <div v-if="!suggestion" class="space-y-4">
          <div class="space-y-2">
            <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500">
              What would you like to improve?
            </label>
            <textarea
              v-model="prompt"
              rows="4"
              :disabled="suggesting"
              placeholder="e.g., Add a new unit on error handling, simplify the beginner explanations in Unit 1, or add more practical exercises..."
              class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] focus:border-violet-500 outline-none text-sm font-semibold resize-y"
            />
            <p class="text-xs font-semibold text-gray-400">
              AI will suggest a structured edit for you to review before any changes are saved.
            </p>
          </div>

          <div class="space-y-2">
            <span class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-400">
              Quick ideas
            </span>
            <div class="flex flex-wrap gap-1.5">
              <button
                v-for="qp in quickPrompts"
                :key="qp"
                type="button"
                :disabled="suggesting"
                @click="prompt = qp; audio.sfx.playClick()"
                class="px-3 py-1.5 rounded-xl bg-slate-100 hover:bg-violet-50 hover:text-violet-700 border border-slate-200 text-xs font-bold text-slate-600 transition cursor-pointer text-left"
              >
                {{ qp }}
              </button>
            </div>
          </div>
        </div>

        <!-- Step 2: Suggested Edit Preview -->
        <div v-else class="space-y-4">
          <div class="p-3.5 rounded-2xl bg-violet-50 border-2 border-violet-200 space-y-1.5">
            <div class="flex items-center justify-between gap-2">
              <span class="text-xs font-extrabold uppercase tracking-wide text-violet-700">
                Suggested Edit — Review Before Proceeding
              </span>
              <span class="px-2 py-0.5 rounded-full bg-white border border-violet-200 text-[10px] font-extrabold text-violet-600">
                {{ suggestion.model }}
              </span>
            </div>
            <p class="text-sm font-extrabold text-slate-800">
              {{ suggestion.proposal.summary }}
            </p>
            <p v-if="suggestion.proposal.rationale" class="text-xs font-semibold text-slate-600">
              {{ suggestion.proposal.rationale }}
            </p>
          </div>

          <div class="space-y-2.5">
            <div class="text-xs font-extrabold uppercase tracking-wide text-gray-400">
              Proposed Changes ({{ suggestion.changes.length }})
            </div>
            <div
              v-for="(chg, idx) in suggestion.changes"
              :key="idx"
              class="p-3.5 rounded-2xl bg-white border-2 border-[#E2E8F0] space-y-2"
            >
              <div class="flex flex-wrap items-center gap-2">
                <span
                  class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full border text-[10px] font-extrabold uppercase"
                  :class="scopeBadgeClass(chg.scope)"
                >
                  <SlidersHorizontal v-if="chg.scope === 'topic'" class="w-3 h-3" />
                  <Layers v-else-if="chg.scope === 'unit'" class="w-3 h-3" />
                  <BookOpen v-else class="w-3 h-3" />
                  {{ chg.scope }}
                </span>
                <span
                  class="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[10px] font-extrabold uppercase"
                  :class="chg.action === 'add' ? 'bg-emerald-100 text-emerald-700' : 'bg-amber-100 text-amber-800'"
                >
                  <PlusCircle v-if="chg.action === 'add'" class="w-3 h-3" />
                  <Pencil v-else class="w-3 h-3" />
                  {{ chg.action }}
                </span>
                <span class="text-sm font-extrabold text-slate-800">
                  {{ chg.target_label }}
                </span>
              </div>
              <ul class="space-y-1 pl-1">
                <li
                  v-for="(d, dIdx) in chg.details"
                  :key="dIdx"
                  class="text-xs font-semibold text-slate-600 flex items-start gap-1.5"
                >
                  <span class="text-violet-500 mt-0.5">•</span>
                  <span>{{ d }}</span>
                </li>
              </ul>
            </div>
          </div>

          <!-- Optional Refinement -->
          <form
            @submit.prevent="requestSuggestion(true)"
            class="pt-2 border-t border-slate-200 space-y-2"
          >
            <label class="block text-xs font-extrabold text-gray-500">
              Want to tweak this suggestion before applying?
            </label>
            <div class="flex gap-2">
              <input
                v-model="refinePrompt"
                type="text"
                :disabled="suggesting || applying"
                placeholder="e.g., Keep the original title, or add one more exercise..."
                class="flex-1 min-w-0 px-3 py-2 rounded-xl border-2 border-[#E2E8F0] focus:border-violet-500 outline-none text-xs font-bold"
              />
              <button
                type="submit"
                :disabled="!refinePrompt.trim() || suggesting || applying"
                class="btn-3d btn-white px-3 py-2 text-xs shrink-0"
              >
                <RefreshCw class="w-3.5 h-3.5" :class="{ 'animate-spin': suggesting }" />
                {{ suggesting ? 'Updating...' : 'Refine' }}
              </button>
            </div>
          </form>
        </div>
      </div>

      <!-- Footer -->
      <div class="p-4 sm:p-5 border-t-2 border-[#E2E8F0] bg-slate-50 flex flex-wrap items-center justify-between gap-2">
        <template v-if="!suggestion">
          <button
            type="button"
            @click="emit('close')"
            :disabled="suggesting"
            class="btn-3d btn-white px-4 py-2 text-xs"
          >
            Cancel
          </button>
          <button
            type="button"
            @click="requestSuggestion(false)"
            :disabled="!prompt.trim() || suggesting"
            class="btn-3d btn-blue px-4 py-2 text-xs"
          >
            <Sparkles class="w-4 h-4" :class="{ 'animate-pulse': suggesting }" />
            {{ suggesting ? 'Generating Suggestion...' : 'Suggest Edit' }}
          </button>
        </template>

        <template v-else>
          <div class="flex items-center gap-2">
            <button
              type="button"
              @click="resetToPrompt"
              :disabled="suggesting || applying"
              class="btn-3d btn-white px-3.5 py-2 text-xs"
            >
              <ArrowLeft class="w-3.5 h-3.5" />
              New Prompt
            </button>
            <button
              type="button"
              @click="emit('close')"
              :disabled="applying"
              class="btn-3d btn-white px-3.5 py-2 text-xs"
            >
              Discard
            </button>
          </div>
          <button
            type="button"
            @click="confirmAndApply"
            :disabled="suggesting || applying"
            class="btn-3d btn-green px-4 py-2 text-xs"
          >
            <Check class="w-4 h-4" />
            {{ applying ? 'Applying...' : 'Proceed & Apply Edit' }}
          </button>
        </template>
      </div>
    </div>
  </div>
</template>
