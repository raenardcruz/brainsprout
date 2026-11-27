<script setup lang="ts">
import { computed, ref } from 'vue';
import {
  AlertTriangle,
  BookmarkCheck,
  Check,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  Copy,
  Eye,
  EyeOff,
  Lightbulb,
  RotateCcw,
  Sparkles,
  XCircle,
} from 'lucide-vue-next';
import { useAudioStore } from '../stores/audio';
import { formatTutorInline } from '../utils/formatTutorText';
import { resolveDynamicString } from './engine';
import type { A2uiAction, A2uiSurfaceState } from './types';

defineOptions({
  name: 'A2uiNode',
});

const props = defineProps<{
  surface: A2uiSurfaceState;
  componentId: string;
  visited?: string[];
  disabled?: boolean;
}>();

const emit = defineEmits<{
  (e: 'trigger', componentId: string, action: A2uiAction, label: string): void;
}>();

const audio = useAudioStore();

const comp = computed(() => props.surface.components[props.componentId]);
const isCycle = computed(() => (props.visited || []).includes(props.componentId));
const nextVisited = computed(() => [...(props.visited || []), props.componentId]);

// Local interactive widget state
const flipped = ref(false);
const showFlashHint = ref(false);
const revealed = ref(false);
const selectedQuizIdx = ref<number | null>(null);
const copiedCode = ref(false);
const expandedSteps = ref<Record<number, boolean>>({ 0: true });
const completedSteps = ref<Record<number, boolean>>({});

const rawComp = computed(() => (comp.value || {}) as unknown as Record<string, unknown>);

function strField(key: string, ...fallbacks: string[]): string {
  for (const k of [key, ...fallbacks]) {
    const v = rawComp.value[k];
    if (typeof v === 'string' && v.length > 0) return v;
  }
  return '';
}

function arrField<T>(key: string, ...fallbacks: string[]): T[] {
  for (const k of [key, ...fallbacks]) {
    const v = rawComp.value[k];
    if (Array.isArray(v)) return v as T[];
  }
  return [];
}

const resolvedText = computed(() => {
  if (!comp.value) return '';
  if (comp.value.component === 'Text') {
    const raw =
      comp.value.text ??
      (rawComp.value.content as string | undefined) ??
      (rawComp.value.body as string | undefined);
    return resolveDynamicString(raw, props.surface.dataModel);
  }
  if (comp.value.component === 'Badge' || comp.value.component === 'Button') {
    return resolveDynamicString(comp.value.label, props.surface.dataModel);
  }
  return '';
});

const childIds = computed(() => {
  const list = arrField<string>('children');
  if (list.length > 0) return list;
  const single = rawComp.value.child;
  return typeof single === 'string' && single ? [single] : [];
});

const calloutBody = computed(() => strField('body', 'text', 'content'));

const stepsList = computed(() => arrField<{ title: string; detail: string }>('steps'));

const compareLeftTitle = computed(() => strField('leftTitle', 'left_title') || 'Option A');
const compareLeftPoints = computed(() => arrField<string>('leftPoints', 'left_points'));
const compareRightTitle = computed(() => strField('rightTitle', 'right_title') || 'Option B');
const compareRightPoints = computed(() => arrField<string>('rightPoints', 'right_points'));

const revealTriggerLabel = computed(
  () => strField('triggerLabel', 'trigger_label') || 'Show hint',
);
const revealContent = computed(() => strField('content', 'body', 'text'));

const quizOptions = computed(() => arrField<string>('options'));
const quizCorrectIndex = computed(() => {
  const v = rawComp.value.correctIndex ?? rawComp.value.correct_index;
  return typeof v === 'number' ? v : 0;
});

const normalizedChips = computed(() =>
  arrField<{ label?: string; action?: A2uiAction }>('chips').map((chip) => ({
    label: chip?.label || 'Ask follow-up',
    action: chip?.action || {
      name: 'ask_followup',
      context: { prompt: chip?.label || 'Tell me more' },
    },
  })),
);

const cardClasses = computed(() => {
  if (!comp.value || comp.value.component !== 'Card') return '';
  switch (comp.value.variant) {
    case 'highlight':
      return 'bg-sky-50 border-sky-200';
    case 'tip':
      return 'bg-green-50 border-[#58CC02]/40';
    case 'warning':
      return 'bg-amber-50 border-amber-200';
    case 'analogy':
      return 'bg-purple-50 border-purple-200';
    default:
      return 'bg-white border-[#E5E5E5]';
  }
});

const badgeClasses = computed(() => {
  if (!comp.value || comp.value.component !== 'Badge') return '';
  switch (comp.value.tone) {
    case 'green':
      return 'bg-green-100 text-[#2D6A00] border-green-300';
    case 'gold':
      return 'bg-amber-100 text-amber-800 border-amber-300';
    case 'purple':
      return 'bg-purple-100 text-purple-800 border-purple-300';
    case 'coral':
      return 'bg-rose-100 text-rose-800 border-rose-300';
    default:
      return 'bg-sky-100 text-sky-800 border-sky-300';
  }
});

const calloutTheme = computed(() => {
  if (!comp.value || comp.value.component !== 'Callout') {
    return { box: 'bg-sky-50 border-sky-200 text-sky-950', title: 'text-sky-700', icon: Lightbulb };
  }
  switch (comp.value.tone) {
    case 'analogy':
      return {
        box: 'bg-purple-50 border-purple-200 text-purple-950',
        title: 'text-purple-700',
        icon: Sparkles,
      };
    case 'warning':
      return {
        box: 'bg-amber-50 border-amber-200 text-amber-950',
        title: 'text-amber-700',
        icon: AlertTriangle,
      };
    case 'takeaway':
      return {
        box: 'bg-green-50 border-[#58CC02]/40 text-[#1F4A00]',
        title: 'text-[#46A302]',
        icon: BookmarkCheck,
      };
    default:
      return {
        box: 'bg-sky-50 border-sky-200 text-sky-950',
        title: 'text-sky-700',
        icon: Lightbulb,
      };
  }
});

function toggleStep(idx: number) {
  audio.sfx.playClick();
  expandedSteps.value[idx] = !expandedSteps.value[idx];
}

function toggleStepDone(idx: number) {
  audio.sfx.playSelect();
  completedSteps.value[idx] = !completedSteps.value[idx];
  if (completedSteps.value[idx] && comp.value?.component === 'Steps') {
    const nextIdx = idx + 1;
    if (nextIdx < stepsList.value.length) {
      expandedSteps.value[nextIdx] = true;
    }
  }
}

function toggleFlip() {
  audio.sfx.playSelect();
  flipped.value = !flipped.value;
}

function toggleReveal() {
  audio.sfx.playClick();
  revealed.value = !revealed.value;
}

function pickQuizOption(idx: number, correctIndex: number) {
  if (selectedQuizIdx.value !== null) return;
  selectedQuizIdx.value = idx;
  if (idx === correctIndex) {
    audio.sfx.playCorrect(1);
  } else {
    audio.sfx.playWrong();
  }
}

function resetQuiz() {
  audio.sfx.playClick();
  selectedQuizIdx.value = null;
}

async function copyCode(code: string) {
  try {
    await navigator.clipboard.writeText(code);
    copiedCode.value = true;
    audio.sfx.playClick();
    window.setTimeout(() => {
      copiedCode.value = false;
    }, 1800);
  } catch {
    // Ignore clipboard failure in restricted contexts
  }
}
</script>

<template>
  <template v-if="comp && !isCycle">
    <!-- Column -->
    <div
      v-if="comp.component === 'Column'"
      class="flex flex-col"
      :class="comp.gap === 'sm' ? 'gap-2' : 'gap-3'"
    >
      <A2uiNode
        v-for="childId in childIds"
        :key="childId"
        :surface="surface"
        :component-id="childId"
        :visited="nextVisited"
        :disabled="disabled"
        @trigger="(cid, act, lbl) => emit('trigger', cid, act, lbl)"
      />
    </div>

    <!-- Row -->
    <div
      v-else-if="comp.component === 'Row'"
      class="flex items-center"
      :class="[comp.wrap !== false ? 'flex-wrap' : '', comp.gap === 'sm' ? 'gap-1.5' : 'gap-2.5']"
    >
      <A2uiNode
        v-for="childId in childIds"
        :key="childId"
        :surface="surface"
        :component-id="childId"
        :visited="nextVisited"
        :disabled="disabled"
        @trigger="(cid, act, lbl) => emit('trigger', cid, act, lbl)"
      />
    </div>

    <!-- Card -->
    <div
      v-else-if="comp.component === 'Card'"
      class="rounded-2xl border-2 p-3.5 shadow-xs space-y-2.5"
      :class="cardClasses"
    >
      <A2uiNode
        v-if="comp.child"
        :surface="surface"
        :component-id="comp.child"
        :visited="nextVisited"
        :disabled="disabled"
        @trigger="(cid, act, lbl) => emit('trigger', cid, act, lbl)"
      />
      <A2uiNode
        v-for="childId in comp.children || []"
        :key="childId"
        :surface="surface"
        :component-id="childId"
        :visited="nextVisited"
        :disabled="disabled"
        @trigger="(cid, act, lbl) => emit('trigger', cid, act, lbl)"
      />
    </div>

    <!-- Text -->
    <h3
      v-else-if="comp.component === 'Text' && comp.variant === 'h3'"
      class="font-display text-base font-bold text-[#3C3C3C] leading-snug"
      v-html="formatTutorInline(resolvedText)"
    />
    <h4
      v-else-if="comp.component === 'Text' && comp.variant === 'h4'"
      class="font-display text-sm font-bold text-[#3C3C3C] leading-snug"
      v-html="formatTutorInline(resolvedText)"
    />
    <p
      v-else-if="comp.component === 'Text' && comp.variant === 'caption'"
      class="text-xs font-semibold text-gray-500 leading-relaxed"
      v-html="formatTutorInline(resolvedText)"
    />
    <pre
      v-else-if="comp.component === 'Text' && comp.variant === 'code'"
      class="p-3 rounded-xl bg-slate-900 text-slate-100 text-xs font-mono overflow-x-auto"
    ><code>{{ resolvedText }}</code></pre>
    <div
      v-else-if="comp.component === 'Text'"
      class="text-sm font-semibold text-[#3C3C3C] leading-relaxed"
      v-html="formatTutorInline(resolvedText)"
    />

    <!-- Badge -->
    <span
      v-else-if="comp.component === 'Badge'"
      class="inline-flex items-center px-2.5 py-0.5 rounded-full border text-[11px] font-extrabold uppercase tracking-wider"
      :class="badgeClasses"
    >
      {{ resolvedText }}
    </span>

    <!-- Divider -->
    <div v-else-if="comp.component === 'Divider'" class="flex items-center gap-2 py-1">
      <div class="h-px flex-1 bg-gray-200" />
      <span v-if="comp.label" class="text-[10px] font-extrabold uppercase tracking-wider text-gray-400">
        {{ comp.label }}
      </span>
      <div v-if="comp.label" class="h-px flex-1 bg-gray-200" />
    </div>

    <!-- List -->
    <component
      :is="comp.ordered ? 'ol' : 'ul'"
      v-else-if="comp.component === 'List'"
      class="space-y-1.5 pl-5 text-sm font-semibold text-[#3C3C3C]"
      :class="comp.ordered ? 'list-decimal' : 'list-disc'"
    >
      <li
        v-for="(item, i) in comp.items || []"
        :key="i"
        class="leading-relaxed"
        v-html="formatTutorInline(item)"
      />
    </component>

    <!-- Button -->
    <button
      v-else-if="comp.component === 'Button'"
      type="button"
      :disabled="disabled"
      @click="audio.sfx.playClick(); emit('trigger', comp.id, comp.action, resolvedText)"
      class="text-xs px-3.5 py-2"
      :class="[
        comp.variant === 'gold'
          ? 'btn-3d btn-gold'
          : comp.variant === 'secondary'
          ? 'btn-3d btn-white'
          : comp.variant === 'ghost'
          ? 'inline-flex items-center gap-1.5 rounded-xl px-3 py-1.5 font-extrabold text-[#1CB0F6] hover:bg-sky-50 cursor-pointer disabled:opacity-50'
          : 'btn-3d btn-blue',
      ]"
    >
      {{ resolvedText }}
    </button>

    <!-- Callout -->
    <div
      v-else-if="comp.component === 'Callout'"
      class="rounded-2xl border-2 p-3.5 flex items-start gap-2.5"
      :class="calloutTheme.box"
    >
      <component :is="calloutTheme.icon" class="w-4 h-4 shrink-0 mt-0.5" :class="calloutTheme.title" />
      <div class="space-y-1 min-w-0">
        <div class="text-xs font-extrabold uppercase tracking-wider" :class="calloutTheme.title">
          {{ comp.title }}
        </div>
        <div
          class="text-sm font-semibold leading-relaxed"
          v-html="formatTutorInline(calloutBody)"
        />
      </div>
    </div>

    <!-- Steps (interactive walkthrough) -->
    <div
      v-else-if="comp.component === 'Steps'"
      class="rounded-2xl border-2 border-[#E5E5E5] bg-white p-3.5 space-y-2.5"
    >
      <div class="flex items-center justify-between gap-2">
        <div class="text-xs font-extrabold uppercase tracking-wider text-gray-500">
          {{ comp.title || 'Step-by-Step Breakdown' }}
        </div>
        <span class="text-[11px] font-extrabold text-[#46A302] bg-green-50 px-2 py-0.5 rounded-full">
          {{ Object.values(completedSteps).filter(Boolean).length }} / {{ stepsList.length }} checked
        </span>
      </div>

      <div class="space-y-2">
        <div
          v-for="(step, idx) in stepsList"
          :key="idx"
          class="rounded-xl border transition-colors"
          :class="
            completedSteps[idx]
              ? 'border-[#58CC02]/50 bg-green-50/40'
              : 'border-gray-200 bg-[#FAFBF8]'
          "
        >
          <div class="flex items-center gap-2 p-2.5">
            <button
              type="button"
              @click="toggleStepDone(idx)"
              class="w-6 h-6 rounded-full text-xs font-extrabold flex items-center justify-center shrink-0 border-2 cursor-pointer transition-colors"
              :class="
                completedSteps[idx]
                  ? 'bg-[#58CC02] border-[#46A302] text-white'
                  : 'bg-white border-gray-300 text-gray-600 hover:border-[#58CC02]'
              "
              :title="completedSteps[idx] ? 'Mark unreviewed' : 'Mark step understood'"
            >
              <Check v-if="completedSteps[idx]" class="w-3.5 h-3.5 stroke-[3]" />
              <span v-else>{{ idx + 1 }}</span>
            </button>
            <button
              type="button"
              @click="toggleStep(idx)"
              class="flex-1 flex items-center justify-between gap-2 text-left cursor-pointer"
            >
              <span class="text-xs font-extrabold text-[#3C3C3C]">{{ step.title }}</span>
              <ChevronDown v-if="expandedSteps[idx]" class="w-4 h-4 text-gray-400 shrink-0" />
              <ChevronRight v-else class="w-4 h-4 text-gray-400 shrink-0" />
            </button>
          </div>
          <div
            v-if="expandedSteps[idx]"
            class="px-3 pb-3 pl-10 text-xs font-semibold text-gray-700 leading-relaxed"
            v-html="formatTutorInline(step.detail)"
          />
        </div>
      </div>
    </div>

    <!-- Compare -->
    <div
      v-else-if="comp.component === 'Compare'"
      class="grid grid-cols-1 sm:grid-cols-2 gap-2.5"
    >
      <div class="rounded-2xl border-2 border-sky-200 bg-sky-50/60 p-3 space-y-1.5">
        <div class="text-xs font-extrabold uppercase tracking-wider text-sky-700">
          {{ compareLeftTitle }}
        </div>
        <ul class="space-y-1 text-xs font-semibold text-sky-950 list-disc pl-4">
          <li v-for="(pt, i) in compareLeftPoints" :key="i" v-html="formatTutorInline(pt)" />
        </ul>
      </div>
      <div class="rounded-2xl border-2 border-purple-200 bg-purple-50/60 p-3 space-y-1.5">
        <div class="text-xs font-extrabold uppercase tracking-wider text-purple-700">
          {{ compareRightTitle }}
        </div>
        <ul class="space-y-1 text-xs font-semibold text-purple-950 list-disc pl-4">
          <li v-for="(pt, i) in compareRightPoints" :key="i" v-html="formatTutorInline(pt)" />
        </ul>
      </div>
    </div>

    <!-- Flashcard (interactive flip) -->
    <div
      v-else-if="comp.component === 'Flashcard'"
      @click="toggleFlip"
      role="button"
      tabindex="0"
      @keydown.enter.prevent="toggleFlip"
      @keydown.space.prevent="toggleFlip"
      class="rounded-2xl border-2 p-4 cursor-pointer transition-all select-none shadow-xs"
      :class="
        flipped
          ? 'bg-gradient-to-br from-green-50 to-emerald-50 border-[#58CC02]'
          : 'bg-gradient-to-br from-white to-sky-50 border-[#1CB0F6]'
      "
    >
      <div class="flex items-center justify-between gap-2 mb-2">
        <span
          class="px-2 py-0.5 rounded-full text-[10px] font-extrabold uppercase tracking-wider"
          :class="flipped ? 'bg-[#58CC02] text-white' : 'bg-[#1CB0F6] text-white'"
        >
          {{ flipped ? 'Back · Answer' : 'Front · Prompt' }}
        </span>
        <span class="text-[11px] font-bold text-gray-500">Tap to flip</span>
      </div>
      <div
        class="text-sm font-bold text-[#3C3C3C] leading-relaxed"
        v-html="formatTutorInline(flipped ? (comp.back || '') : (comp.front || ''))"
      />
      <div v-if="comp.hint && !flipped" class="mt-2.5 pt-2 border-t border-sky-200/70">
        <button
          type="button"
          @click.stop="audio.sfx.playClick(); showFlashHint = !showFlashHint"
          class="text-[11px] font-extrabold text-sky-700 hover:underline cursor-pointer"
        >
          {{ showFlashHint ? 'Hide hint' : 'Need a hint?' }}
        </button>
        <p v-if="showFlashHint" class="text-xs font-semibold text-sky-900 mt-1">
          {{ comp.hint }}
        </p>
      </div>
    </div>

    <!-- Reveal (spoiler-safe hint / answer / detail) -->
    <div
      v-else-if="comp.component === 'Reveal'"
      class="rounded-2xl border-2 overflow-hidden"
      :class="
        comp.tone === 'answer'
          ? 'border-purple-200 bg-purple-50/50'
          : 'border-amber-200 bg-amber-50/60'
      "
    >
      <button
        type="button"
        @click="toggleReveal"
        class="w-full px-3.5 py-2.5 flex items-center justify-between gap-2 text-xs font-extrabold cursor-pointer"
        :class="comp.tone === 'answer' ? 'text-purple-800' : 'text-amber-800'"
      >
        <span class="flex items-center gap-1.5">
          <EyeOff v-if="revealed" class="w-4 h-4" />
          <Eye v-else class="w-4 h-4" />
          {{ revealTriggerLabel }}
        </span>
        <span class="text-[10px] uppercase tracking-wider opacity-75">
          {{ revealed ? 'Hide' : 'Reveal' }}
        </span>
      </button>
      <div
        v-if="revealed"
        class="px-3.5 pb-3 pt-1 text-sm font-semibold text-[#3C3C3C] border-t border-amber-200/70 leading-relaxed"
        v-html="formatTutorInline(revealContent)"
      />
    </div>

    <!-- MiniQuiz (interactive instant self-check) -->
    <div
      v-else-if="comp.component === 'MiniQuiz'"
      class="rounded-2xl border-2 border-[#E5E5E5] bg-white p-3.5 space-y-2.5"
    >
      <div class="flex items-center justify-between gap-2">
        <span class="px-2 py-0.5 rounded-full bg-purple-100 text-purple-700 text-[10px] font-extrabold uppercase tracking-wider">
          Quick Check
        </span>
        <button
          v-if="selectedQuizIdx !== null"
          type="button"
          @click="resetQuiz"
          class="inline-flex items-center gap-1 text-[11px] font-extrabold text-gray-500 hover:text-gray-800 cursor-pointer"
        >
          <RotateCcw class="w-3 h-3" />
          Retry
        </button>
      </div>

      <div
        class="text-sm font-extrabold text-[#3C3C3C] leading-snug"
        v-html="formatTutorInline(comp.question || '')"
      />

      <div class="space-y-1.5">
        <button
          v-for="(opt, idx) in quizOptions"
          :key="idx"
          type="button"
          :disabled="selectedQuizIdx !== null"
          @click="pickQuizOption(idx, quizCorrectIndex)"
          class="w-full text-left px-3 py-2 rounded-xl border-2 text-xs font-bold flex items-center justify-between gap-2 transition-all cursor-pointer disabled:cursor-default"
          :class="
            selectedQuizIdx === null
              ? 'border-gray-200 bg-[#FAFBF8] hover:border-[#1CB0F6] hover:bg-sky-50'
              : idx === quizCorrectIndex
              ? 'border-[#58CC02] bg-[#D7FFB8] text-[#2D6A00]'
              : selectedQuizIdx === idx
              ? 'border-[#FF4B4B] bg-[#FFDFE0] text-[#9E1C1C]'
              : 'border-gray-200 bg-gray-50 opacity-65'
          "
        >
          <span v-html="formatTutorInline(opt)" />
          <CheckCircle2 v-if="selectedQuizIdx !== null && idx === quizCorrectIndex" class="w-4 h-4 text-[#58CC02] shrink-0" />
          <XCircle v-else-if="selectedQuizIdx === idx && idx !== quizCorrectIndex" class="w-4 h-4 text-[#FF4B4B] shrink-0" />
        </button>
      </div>

      <div
        v-if="selectedQuizIdx !== null && comp.explanation"
        class="p-2.5 rounded-xl text-xs font-semibold leading-relaxed"
        :class="
          selectedQuizIdx === quizCorrectIndex
            ? 'bg-green-50 text-[#2D6A00]'
            : 'bg-rose-50 text-rose-900'
        "
        v-html="formatTutorInline(comp.explanation)"
      />
    </div>

    <!-- CodeBlock -->
    <div
      v-else-if="comp.component === 'CodeBlock'"
      class="rounded-2xl overflow-hidden border-2 border-slate-700 bg-slate-900 text-slate-100"
    >
      <div class="flex items-center justify-between px-3 py-1.5 bg-slate-800 text-[11px] font-bold text-slate-300">
        <span class="uppercase tracking-wider">{{ comp.language || 'code' }}</span>
        <button
          type="button"
          @click="copyCode(comp.code || '')"
          class="inline-flex items-center gap-1 hover:text-white cursor-pointer"
        >
          <Check v-if="copiedCode" class="w-3.5 h-3.5 text-[#58CC02]" />
          <Copy v-else class="w-3.5 h-3.5" />
          {{ copiedCode ? 'Copied' : 'Copy' }}
        </button>
      </div>
      <pre class="p-3 text-xs font-mono overflow-x-auto leading-relaxed"><code>{{ comp.code }}</code></pre>
      <div v-if="comp.caption" class="px-3 py-1.5 bg-slate-800/70 text-[11px] font-semibold text-slate-300">
        {{ comp.caption }}
      </div>
    </div>

    <!-- ActionChips -->
    <div v-else-if="comp.component === 'ActionChips'" class="flex flex-wrap gap-1.5 pt-0.5">
      <button
        v-for="(chip, idx) in normalizedChips"
        :key="idx"
        type="button"
        :disabled="disabled"
        @click="audio.sfx.playClick(); emit('trigger', comp.id, chip.action, chip.label)"
        class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-white border-2 border-sky-200 hover:border-[#1CB0F6] hover:bg-sky-50 text-xs font-extrabold text-sky-700 transition-colors cursor-pointer disabled:opacity-50"
      >
        <Sparkles class="w-3 h-3 text-[#1CB0F6]" />
        {{ chip.label }}
      </button>
    </div>
  </template>
</template>
