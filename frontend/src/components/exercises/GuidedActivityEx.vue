<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import {
  Check,
  CheckCircle2,
  ClipboardCheck,
  Clock,
  Code2,
  Copy,
  Dumbbell,
  Lightbulb,
  Target,
} from 'lucide-vue-next';
import type { GuidedActivityExercise } from '../../types';
import { useAudioStore } from '../../stores/audio';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';

const props = defineProps<{
  exercise: GuidedActivityExercise;
  checked: boolean;
}>();

const emit = defineEmits<{
  (
    e: 'ready-change',
    payload: { canComplete: boolean; confidence: 'nailed' | 'mostly' | 'tricky' | null },
  ): void;
}>();

const audio = useAudioStore();

const checkedSteps = ref<Set<number>>(new Set());
const showHint = ref(false);
const copied = ref(false);
const confidence = ref<'nailed' | 'mostly' | 'tricky' | null>(null);
const reflectionNote = ref('');

const allStepsChecked = computed(() => {
  const total = props.exercise.steps?.length || 0;
  return total === 0 || checkedSteps.value.size >= total;
});

const canComplete = computed(() => allStepsChecked.value && confidence.value !== null);

watch(
  () => props.exercise.id,
  () => {
    checkedSteps.value = new Set();
    showHint.value = false;
    copied.value = false;
    confidence.value = null;
    reflectionNote.value = '';
  },
);

watch(
  [canComplete, confidence],
  () => {
    emit('ready-change', {
      canComplete: canComplete.value,
      confidence: confidence.value,
    });
  },
  { immediate: true },
);

function pickConfidence(val: 'nailed' | 'mostly' | 'tricky') {
  if (props.checked) return;
  audio.sfx.playSelect();
  confidence.value = val;
}

const normalizedCategory = computed(() =>
  (props.exercise.category || 'practice').trim().toLowerCase(),
);

const isProgramming = computed(() =>
  ['programming', 'code', 'coding', 'software', 'dev', 'sql', 'cli'].some((k) =>
    normalizedCategory.value.includes(k),
  ),
);

const isPhysical = computed(() =>
  ['exercise', 'workout', 'fitness', 'physical', 'stretch', 'mobility', 'drill'].some((k) =>
    normalizedCategory.value.includes(k),
  ),
);

const categoryLabel = computed(() => {
  const raw = props.exercise.category?.trim();
  if (!raw) return 'Guided Activity';
  return raw.replace(/_/g, ' ');
});

function toggleStep(idx: number) {
  if (props.checked) return;
  audio.sfx.playSelect();
  const next = new Set(checkedSteps.value);
  if (next.has(idx)) {
    next.delete(idx);
  } else {
    next.add(idx);
  }
  checkedSteps.value = next;
}

async function copyStarterCode() {
  if (!props.exercise.starter_code) return;
  try {
    await navigator.clipboard.writeText(props.exercise.starter_code);
    copied.value = true;
    audio.sfx.playClick();
    window.setTimeout(() => {
      copied.value = false;
    }, 1800);
  } catch {
    // Clipboard unavailable; ignore quietly
  }
}
</script>

<template>
  <div class="space-y-4">
    <!-- Category, Estimate & Completion Badge -->
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex flex-wrap items-center gap-2">
        <span
          class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-extrabold uppercase tracking-wider"
          :class="
            isProgramming
              ? 'bg-violet-100 text-violet-800'
              : isPhysical
              ? 'bg-orange-100 text-orange-800'
              : 'bg-sky-100 text-sky-800'
          "
        >
          <Code2 v-if="isProgramming" class="w-3.5 h-3.5" />
          <Dumbbell v-else-if="isPhysical" class="w-3.5 h-3.5" />
          <ClipboardCheck v-else class="w-3.5 h-3.5" />
          {{ categoryLabel }}
        </span>

        <span
          v-if="exercise.estimated_minutes"
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-slate-100 text-slate-600 text-xs font-bold"
        >
          <Clock class="w-3.5 h-3.5" />
          ~{{ exercise.estimated_minutes }} min
        </span>
      </div>

      <span
        v-if="checked"
        class="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-emerald-100 text-[#059669] text-xs font-extrabold uppercase tracking-wider"
      >
        <CheckCircle2 class="w-3.5 h-3.5" />
        Completed
      </span>
    </div>

    <h2 class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]">
      {{ exercise.prompt }}
    </h2>
    <MediaAttachmentView v-if="exercise.media" :media="exercise.media" />

    <!-- Main Instructions Card -->
    <div class="card-chunky p-4 sm:p-5 space-y-4">
      <div class="space-y-1.5">
        <div class="text-xs font-extrabold uppercase tracking-wider text-gray-400">
          Instructions
        </div>
        <p class="text-base font-semibold text-gray-700 leading-relaxed whitespace-pre-line">
          {{ exercise.instruction }}
        </p>
      </div>

      <!-- Optional Starter Code -->
      <div
        v-if="exercise.starter_code"
        class="rounded-2xl overflow-hidden border-2 border-slate-800 bg-slate-900 text-slate-100"
      >
        <div class="flex items-center justify-between px-3.5 py-2 bg-slate-800/80 border-b border-slate-700">
          <span class="text-[11px] font-extrabold uppercase tracking-wider text-slate-300">
            {{ exercise.language || 'Starter Code' }}
          </span>
          <button
            type="button"
            @click="copyStarterCode"
            class="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg bg-slate-700 hover:bg-slate-600 text-xs font-bold text-slate-100 cursor-pointer"
          >
            <Check v-if="copied" class="w-3.5 h-3.5 text-emerald-400" />
            <Copy v-else class="w-3.5 h-3.5" />
            {{ copied ? 'Copied!' : 'Copy' }}
          </button>
        </div>
        <pre class="p-3.5 text-xs sm:text-sm font-mono overflow-x-auto leading-relaxed"><code>{{ exercise.starter_code }}</code></pre>
      </div>

      <!-- Step-by-Step Checklist -->
      <div v-if="exercise.steps?.length" class="space-y-2">
        <div class="flex items-center justify-between text-xs font-extrabold uppercase tracking-wider text-gray-400">
          <span>Step-by-Step Checklist</span>
          <span class="text-emerald-600">
            {{ checkedSteps.size }} / {{ exercise.steps.length }} steps
          </span>
        </div>

        <div class="space-y-2">
          <button
            v-for="(step, idx) in exercise.steps"
            :key="idx"
            type="button"
            :disabled="checked"
            @click="toggleStep(idx)"
            class="w-full text-left p-3 rounded-2xl border-2 transition-all flex items-start gap-3 cursor-pointer disabled:cursor-default"
            :class="
              checkedSteps.has(idx) || checked
                ? 'border-[#10B981] bg-emerald-50/70 text-[#065F46]'
                : 'border-[#E2E8F0] bg-white hover:bg-slate-50 text-slate-700'
            "
          >
            <span
              class="w-6 h-6 rounded-lg border-2 flex items-center justify-center text-xs font-extrabold shrink-0 mt-0.5 transition-colors"
              :class="
                checkedSteps.has(idx) || checked
                  ? 'border-[#10B981] bg-[#10B981] text-white'
                  : 'border-[#CBD5E1] text-slate-500'
              "
            >
              <Check v-if="checkedSteps.has(idx) || checked" class="w-3.5 h-3.5" />
              <span v-else>{{ idx + 1 }}</span>
            </span>
            <span class="text-sm font-bold leading-snug break-words">{{ step }}</span>
          </button>
        </div>
      </div>

      <!-- Expected Output / Success Criteria -->
      <div
        v-if="exercise.expected_output"
        class="p-3.5 rounded-2xl bg-emerald-50 border-2 border-emerald-200 flex items-start gap-2.5"
      >
        <Target class="w-5 h-5 text-[#059669] shrink-0 mt-0.5" />
        <div>
          <div class="text-xs font-extrabold uppercase tracking-wider text-[#059669]">
            What Done Looks Like
          </div>
          <div class="text-sm font-bold text-[#065F46] mt-0.5 whitespace-pre-line">
            {{ exercise.expected_output }}
          </div>
        </div>
      </div>

      <!-- Quick Self-Check & Reflection -->
      <div class="p-3.5 rounded-2xl bg-slate-50 border-2 border-[#E2E8F0] space-y-3">
        <div class="flex items-center justify-between gap-2">
          <span class="text-xs font-extrabold uppercase tracking-wider text-slate-600">
            Quick Self-Check (Required)
          </span>
          <span v-if="!allStepsChecked" class="text-[11px] font-bold text-amber-700">
            Check all {{ exercise.steps?.length }} steps first
          </span>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
          <button
            type="button"
            :disabled="checked"
            @click="pickConfidence('nailed')"
            class="px-3 py-2.5 rounded-xl border-2 text-xs font-extrabold transition-all cursor-pointer disabled:cursor-default"
            :class="
              confidence === 'nailed'
                ? 'border-[#10B981] bg-emerald-50 text-[#065F46]'
                : 'border-[#E2E8F0] bg-white hover:border-gray-300 text-slate-700'
            "
          >
            🎯 Nailed it!
          </button>
          <button
            type="button"
            :disabled="checked"
            @click="pickConfidence('mostly')"
            class="px-3 py-2.5 rounded-xl border-2 text-xs font-extrabold transition-all cursor-pointer disabled:cursor-default"
            :class="
              confidence === 'mostly'
                ? 'border-[#0EA5E9] bg-sky-50 text-sky-900'
                : 'border-[#E2E8F0] bg-white hover:border-gray-300 text-slate-700'
            "
          >
            🌱 Mostly got it
          </button>
          <button
            type="button"
            :disabled="checked"
            @click="pickConfidence('tricky')"
            class="px-3 py-2.5 rounded-xl border-2 text-xs font-extrabold transition-all cursor-pointer disabled:cursor-default"
            :class="
              confidence === 'tricky'
                ? 'border-[#F59E0B] bg-amber-50 text-amber-900'
                : 'border-[#E2E8F0] bg-white hover:border-gray-300 text-slate-700'
            "
          >
            🤔 Still tricky (review later)
          </button>
        </div>

        <input
          v-model="reflectionNote"
          :disabled="checked"
          type="text"
          placeholder="What did you notice or create? (optional quick reflection)"
          class="w-full px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-semibold text-slate-700 outline-none focus:border-[#10B981]"
        />
      </div>

      <!-- Optional Hint -->
      <div v-if="exercise.hint && !checked">
        <button
          type="button"
          @click="showHint = !showHint; audio.sfx.playClick()"
          class="inline-flex items-center gap-1.5 text-xs font-extrabold text-sky-600 hover:text-sky-700 cursor-pointer"
        >
          <Lightbulb class="w-4 h-4" />
          {{ showHint ? 'Hide Hint' : 'Need a Hint?' }}
        </button>
        <p
          v-if="showHint"
          class="mt-2 p-3 rounded-2xl bg-sky-50 border border-sky-200 text-xs font-bold text-sky-900"
        >
          {{ exercise.hint }}
        </p>
      </div>
    </div>

    <p v-if="!checked" class="text-xs font-bold text-gray-500 text-center">
      <template v-if="canComplete">
        Ready! Press <span class="text-[#059669] font-extrabold">Done with Exercise</span> below to continue.
      </template>
      <template v-else>
        Check off all steps above and pick how it went to unlock <span class="text-[#059669] font-extrabold">Done with Exercise</span>.
      </template>
    </p>
  </div>
</template>
