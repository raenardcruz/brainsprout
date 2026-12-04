<script setup lang="ts">
import { ref } from 'vue';
import {
  ArrowDown,
  ArrowUp,
  CheckSquare,
  Code2,
  FlaskConical,
  Image as ImageIcon,
  Link2,
  ListOrdered,
  Music,
  Plus,
  TextCursorInput,
  Trash2,
  Video,
} from 'lucide-vue-next';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';
import MediaPickerModal from './MediaPickerModal.vue';
import { useAudioStore } from '../../stores/audio';
import type {
  Exercise,
  FillBlankExercise,
  MediaAttachment,
} from '../../types';

const props = defineProps<{
  exercises: Exercise[];
}>();

const emit = defineEmits<{
  (e: 'update:exercises', value: Exercise[]): void;
}>();

const audio = useAudioStore();

const mediaPickerExIdx = ref<{ index: number; kind: 'image' | 'audio' | 'video' } | null>(null);

function shortId(prefix: string): string {
  return `${prefix}_${Math.random().toString(36).slice(2, 9)}`;
}

function cloneExercises(): Exercise[] {
  return JSON.parse(JSON.stringify(props.exercises)) as Exercise[];
}

function commit(next: Exercise[]) {
  emit('update:exercises', next);
}

function addExercise(type: Exercise['type']) {
  audio.sfx.playClick();
  const next = cloneExercises();
  const id = shortId('ex');

  let ex: Exercise;
  switch (type) {
    case 'multiple_choice':
      ex = {
        type: 'multiple_choice',
        id,
        prompt: 'Which option is correct?',
        options: ['Option A', 'Option B', 'Option C'],
        correct_index: 0,
        explanation: 'Option A is correct because...',
        misconception_note: '',
        hint: null,
        media: null,
      };
      break;
    case 'fill_blank':
      ex = {
        type: 'fill_blank',
        id,
        prompt: 'Complete the sentence with the right term:',
        sentence_parts: ['In Python, ', ' displays output to the console.'],
        correct_answers: ['print()'],
        word_bank: ['print()', 'return', 'input()'],
        explanation: 'print() writes values to standard output.',
        misconception_note: '',
        hint: null,
        media: null,
      };
      break;
    case 'match_pairs':
      ex = {
        type: 'match_pairs',
        id,
        prompt: 'Match each concept with its meaning:',
        pairs: [
          { left: 'Term 1', right: 'Definition 1' },
          { left: 'Term 2', right: 'Definition 2' },
        ],
        explanation: 'Each term pairs directly with its matching definition.',
        misconception_note: '',
        hint: null,
        media: null,
      };
      break;
    case 'order_sequence':
      ex = {
        type: 'order_sequence',
        id,
        prompt: 'Arrange these steps in the correct order:',
        items: ['Step 1', 'Step 2', 'Step 3'],
        explanation: 'Follow this logical sequence from start to finish.',
        misconception_note: '',
        hint: null,
        media: null,
      };
      break;
    case 'true_false_spot':
      ex = {
        type: 'true_false_spot',
        id,
        prompt: 'Decide if this statement is true or spot the error:',
        statement: 'Water freezes at 0 degrees Celsius at standard pressure.',
        is_true: true,
        flawed_segment: null,
        correction: null,
        explanation: 'At 1 atm pressure, pure water freezes at 0°C.',
        misconception_note: '',
        hint: null,
        media: null,
      };
      break;
    case 'guided_activity':
    default:
      ex = {
        type: 'guided_activity',
        id,
        prompt: 'Hands-on Mini Lab',
        category: 'coding',
        instruction: 'Try writing and running this small exercise yourself.',
        steps: ['Read the starter snippet', 'Run it locally', 'Verify the output'],
        starter_code: '',
        language: 'python',
        expected_output: '',
        estimated_minutes: 5,
        explanation: 'Completing the hands-on steps builds practical fluency.',
        misconception_note: '',
        hint: null,
        media: null,
      };
      break;
  }

  next.push(ex);
  commit(next);
}

function removeExercise(idx: number) {
  audio.sfx.playClick();
  const next = cloneExercises();
  next.splice(idx, 1);
  commit(next);
}

function moveExercise(idx: number, dir: -1 | 1) {
  const target = idx + dir;
  if (target < 0 || target >= props.exercises.length) return;
  audio.sfx.playClick();
  const next = cloneExercises();
  [next[idx], next[target]] = [next[target], next[idx]];
  commit(next);
}

function patchExercise(idx: number, patch: Record<string, unknown>) {
  const next = cloneExercises();
  next[idx] = { ...next[idx], ...patch } as Exercise;
  commit(next);
}

// Fill-blank helpers: join/split using `___`
function getFillTemplate(ex: FillBlankExercise): string {
  if (ex.sentence_parts.length === 0) return '___';
  return ex.sentence_parts.join('___');
}

function updateFillTemplate(idx: number, template: string) {
  const next = cloneExercises();
  const ex = next[idx];
  if (ex.type !== 'fill_blank') return;
  const parts = template.split('___');
  const neededBlanks = Math.max(1, parts.length - 1);
  const adjustedParts = parts.length >= 2 ? parts : [template, ''];
  const answers = [...ex.correct_answers];
  while (answers.length < neededBlanks) answers.push('answer');
  while (answers.length > neededBlanks) answers.pop();

  const bankSet = new Set(ex.word_bank);
  for (const a of answers) {
    if (a.trim()) bankSet.add(a);
  }
  ex.sentence_parts = adjustedParts;
  ex.correct_answers = answers;
  ex.word_bank = Array.from(bankSet);
  commit(next);
}

function updateFillAnswersCsv(idx: number, raw: string) {
  const next = cloneExercises();
  const ex = next[idx];
  if (ex.type !== 'fill_blank') return;
  const answers = raw.split(',').map((s) => s.trim());
  ex.correct_answers = answers;
  const bankSet = new Set(ex.word_bank.filter((w) => w.trim()));
  for (const a of answers) {
    if (a) bankSet.add(a);
  }
  ex.word_bank = Array.from(bankSet);
  commit(next);
}

function updateFillBankCsv(idx: number, raw: string) {
  const next = cloneExercises();
  const ex = next[idx];
  if (ex.type !== 'fill_blank') return;
  const words = raw
    .split(',')
    .map((s) => s.trim())
    .filter(Boolean);
  for (const ans of ex.correct_answers) {
    if (ans.trim() && !words.some((w) => w.toLowerCase() === ans.trim().toLowerCase())) {
      words.unshift(ans.trim());
    }
  }
  ex.word_bank = words;
  commit(next);
}

// Multiple choice option helpers
function updateMcOption(exIdx: number, optIdx: number, val: string) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'multiple_choice') return;
  ex.options[optIdx] = val;
  commit(next);
}

function addMcOption(exIdx: number) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'multiple_choice') return;
  ex.options.push(`Option ${ex.options.length + 1}`);
  commit(next);
}

function removeMcOption(exIdx: number, optIdx: number) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'multiple_choice' || ex.options.length <= 2) return;
  ex.options.splice(optIdx, 1);
  if (ex.correct_index >= ex.options.length) {
    ex.correct_index = ex.options.length - 1;
  }
  commit(next);
}

// Match pairs helpers
function updatePair(exIdx: number, pIdx: number, side: 'left' | 'right', val: string) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'match_pairs') return;
  ex.pairs[pIdx][side] = val;
  commit(next);
}

function addPair(exIdx: number) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'match_pairs') return;
  ex.pairs.push({
    left: `Term ${ex.pairs.length + 1}`,
    right: `Definition ${ex.pairs.length + 1}`,
  });
  commit(next);
}

function removePair(exIdx: number, pIdx: number) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'match_pairs' || ex.pairs.length <= 2) return;
  ex.pairs.splice(pIdx, 1);
  commit(next);
}

// Sequence / Guided steps helpers
function updateOrderItemsLines(exIdx: number, raw: string) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'order_sequence') return;
  ex.items = raw.split('\n');
  commit(next);
}

function updateGuidedStepsLines(exIdx: number, raw: string) {
  const next = cloneExercises();
  const ex = next[exIdx];
  if (ex.type !== 'guided_activity') return;
  ex.steps = raw.split('\n');
  commit(next);
}

// Media attachment helpers
function setMediaKind(exIdx: number, kind: 'none' | MediaAttachment['kind']) {
  if (kind === 'none') {
    patchExercise(exIdx, { media: null });
    return;
  }
  const existing = props.exercises[exIdx]?.media;
  if (kind === 'code') {
    patchExercise(exIdx, {
      media: {
        kind: 'code',
        code: existing?.code ?? '# snippet',
        language: existing?.language ?? 'python',
        caption: existing?.caption ?? '',
      },
    });
  } else {
    patchExercise(exIdx, {
      media: {
        kind,
        url: existing?.url ?? '',
        caption: existing?.caption ?? '',
        alt: existing?.alt ?? '',
      },
    });
  }
}

function updateMediaField(exIdx: number, field: keyof MediaAttachment, value: string | null) {
  const existing = props.exercises[exIdx]?.media;
  if (!existing) return;
  patchExercise(exIdx, {
    media: {
      ...existing,
      [field]: value,
    },
  });
}

function handleMediaPicked(payload: {
  url: string;
  media_type: 'image' | 'audio' | 'video';
}) {
  if (!mediaPickerExIdx.value) return;
  const { index, kind } = mediaPickerExIdx.value;
  const existing = props.exercises[index]?.media;
  patchExercise(index, {
    media: {
      ...(existing ?? { kind }),
      kind,
      url: payload.url,
    },
  });
  mediaPickerExIdx.value = null;
}

const EXERCISE_BUTTONS: { type: Exercise['type']; label: string; icon: unknown }[] = [
  { type: 'multiple_choice', label: 'Multiple Choice', icon: CheckSquare },
  { type: 'fill_blank', label: 'Fill in Blank', icon: TextCursorInput },
  { type: 'match_pairs', label: 'Match Pairs', icon: Link2 },
  { type: 'order_sequence', label: 'Order Steps', icon: ListOrdered },
  { type: 'true_false_spot', label: 'True / False', icon: CheckSquare },
  { type: 'guided_activity', label: 'Hands-on Activity', icon: FlaskConical },
];

function labelForType(t: Exercise['type']): string {
  return EXERCISE_BUTTONS.find((b) => b.type === t)?.label ?? t;
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h3 class="font-display text-lg font-bold text-[#1E293B]">Quizzes & Interactive Exercises</h3>
        <p class="text-xs font-bold text-gray-500">
          Add any mix of quiz types and attach optional code, images, audio, or video to questions.
        </p>
      </div>
      <div class="flex flex-wrap gap-1.5">
        <button
          v-for="btn in EXERCISE_BUTTONS"
          :key="btn.type"
          @click="addExercise(btn.type)"
          class="px-2.5 py-1.5 rounded-xl border-2 border-[#E2E8F0] hover:border-[#10B981] hover:bg-emerald-50 text-xs font-extrabold text-gray-700 inline-flex items-center gap-1 cursor-pointer bg-white"
        >
          <Plus class="w-3.5 h-3.5 text-[#10B981]" />
          {{ btn.label }}
        </button>
      </div>
    </div>

    <div
      v-if="exercises.length === 0"
      class="card-chunky p-8 text-center border-dashed border-2 border-gray-300 bg-white/70"
    >
      <p class="text-sm font-bold text-gray-500 mb-3">
        No exercises yet — add at least one quiz or hands-on activity!
      </p>
      <button @click="addExercise('multiple_choice')" class="btn-3d btn-green px-4 py-2 text-xs">
        <Plus class="w-4 h-4" />
        Add Multiple Choice Question
      </button>
    </div>

    <div
      v-for="(ex, idx) in exercises"
      :key="ex.id"
      class="card-chunky p-4 sm:p-5 space-y-3.5 bg-white"
    >
      <!-- Exercise Header -->
      <div class="flex items-center justify-between gap-2 pb-2.5 border-b-2 border-[#E2E8F0]">
        <div class="flex items-center gap-2">
          <span class="px-2.5 py-1 rounded-xl bg-amber-50 border border-amber-200 text-xs font-extrabold text-amber-800">
            Q{{ idx + 1 }} · {{ labelForType(ex.type) }}
          </span>
        </div>
        <div class="flex items-center gap-1.5">
          <button
            @click="moveExercise(idx, -1)"
            :disabled="idx === 0"
            class="p-1.5 rounded-lg border border-gray-200 hover:bg-gray-50 disabled:opacity-40 cursor-pointer"
          >
            <ArrowUp class="w-3.5 h-3.5" />
          </button>
          <button
            @click="moveExercise(idx, 1)"
            :disabled="idx === exercises.length - 1"
            class="p-1.5 rounded-lg border border-gray-200 hover:bg-gray-50 disabled:opacity-40 cursor-pointer"
          >
            <ArrowDown class="w-3.5 h-3.5" />
          </button>
          <button
            @click="removeExercise(idx)"
            class="p-1.5 rounded-lg border border-rose-200 text-rose-600 hover:bg-rose-50 cursor-pointer"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <!-- Prompt -->
      <div>
        <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
          Question Prompt *
        </label>
        <input
          :value="ex.prompt"
          @input="patchExercise(idx, { prompt: ($event.target as HTMLInputElement).value })"
          type="text"
          class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-bold"
        />
      </div>

      <!-- Optional Exercise Media Attachment -->
      <div class="p-3 rounded-2xl bg-[#F8FAFC] border border-[#E2E8F0] space-y-2.5">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="text-[11px] font-extrabold uppercase tracking-wide text-gray-500">
            Optional Question Media / Code Snippet
          </span>
          <div class="flex flex-wrap gap-1">
            <button
              @click="setMediaKind(idx, 'none')"
              class="px-2 py-1 rounded-lg text-[11px] font-extrabold border cursor-pointer"
              :class="!ex.media ? 'bg-[#1E293B] text-white border-[#1E293B]' : 'bg-white text-gray-600 border-gray-200'"
            >
              None
            </button>
            <button
              @click="setMediaKind(idx, 'image')"
              class="px-2 py-1 rounded-lg text-[11px] font-extrabold border cursor-pointer inline-flex items-center gap-1"
              :class="ex.media?.kind === 'image' ? 'bg-emerald-600 text-white border-emerald-600' : 'bg-white text-gray-600 border-gray-200'"
            >
              <ImageIcon class="w-3 h-3" /> Image
            </button>
            <button
              @click="setMediaKind(idx, 'audio')"
              class="px-2 py-1 rounded-lg text-[11px] font-extrabold border cursor-pointer inline-flex items-center gap-1"
              :class="ex.media?.kind === 'audio' ? 'bg-emerald-600 text-white border-emerald-600' : 'bg-white text-gray-600 border-gray-200'"
            >
              <Music class="w-3 h-3" /> Audio
            </button>
            <button
              @click="setMediaKind(idx, 'video')"
              class="px-2 py-1 rounded-lg text-[11px] font-extrabold border cursor-pointer inline-flex items-center gap-1"
              :class="ex.media?.kind === 'video' ? 'bg-emerald-600 text-white border-emerald-600' : 'bg-white text-gray-600 border-gray-200'"
            >
              <Video class="w-3 h-3" /> Video
            </button>
            <button
              @click="setMediaKind(idx, 'code')"
              class="px-2 py-1 rounded-lg text-[11px] font-extrabold border cursor-pointer inline-flex items-center gap-1"
              :class="ex.media?.kind === 'code' ? 'bg-emerald-600 text-white border-emerald-600' : 'bg-white text-gray-600 border-gray-200'"
            >
              <Code2 class="w-3 h-3" /> Code
            </button>
          </div>
        </div>

        <template v-if="ex.media">
          <div v-if="ex.media.kind === 'code'" class="space-y-2">
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
              <input
                :value="ex.media.language ?? 'python'"
                @input="updateMediaField(idx, 'language', ($event.target as HTMLInputElement).value)"
                placeholder="Language (e.g. python)"
                class="px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold"
              />
              <input
                :value="ex.media.caption ?? ''"
                @input="updateMediaField(idx, 'caption', ($event.target as HTMLInputElement).value || null)"
                placeholder="Caption (optional)"
                class="px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-semibold"
              />
            </div>
            <textarea
              :value="ex.media.code ?? ''"
              @input="updateMediaField(idx, 'code', ($event.target as HTMLTextAreaElement).value)"
              rows="4"
              class="w-full px-3 py-2 rounded-xl border border-slate-700 bg-slate-900 text-emerald-300 font-mono text-xs"
            />
          </div>

          <div v-else class="space-y-2">
            <div class="flex flex-wrap gap-2">
              <input
                :value="ex.media.url ?? ''"
                @input="updateMediaField(idx, 'url', ($event.target as HTMLInputElement).value)"
                placeholder="Media URL or click Upload / Library..."
                class="flex-1 min-w-[200px] px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold"
              />
              <button
                @click="
                  mediaPickerExIdx = {
                    index: idx,
                    kind: ex.media.kind as 'image' | 'audio' | 'video',
                  }
                "
                class="btn-3d btn-green px-3 py-1 text-xs"
              >
                Upload / Library
              </button>
            </div>
            <input
              :value="ex.media.caption ?? ''"
              @input="updateMediaField(idx, 'caption', ($event.target as HTMLInputElement).value || null)"
              placeholder="Caption (optional)"
              class="w-full px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-semibold"
            />
            <MediaAttachmentView v-if="ex.media.url" :media="ex.media" />
          </div>
        </template>
      </div>

      <!-- Multiple Choice Fields -->
      <div v-if="ex.type === 'multiple_choice'" class="space-y-2">
        <div class="flex items-center justify-between">
          <label class="text-[11px] font-extrabold uppercase tracking-wide text-gray-500">
            Options (select the correct radio button)
          </label>
          <button
            @click="addMcOption(idx)"
            class="text-xs font-extrabold text-[#059669] hover:underline cursor-pointer"
          >
            + Add Option
          </button>
        </div>
        <div
          v-for="(opt, oIdx) in ex.options"
          :key="oIdx"
          class="flex items-center gap-2"
        >
          <input
            type="radio"
            :name="`mc-correct-${ex.id}`"
            :checked="ex.correct_index === oIdx"
            @change="patchExercise(idx, { correct_index: oIdx })"
            class="w-4 h-4 accent-[#10B981] cursor-pointer"
          />
          <input
            :value="opt"
            @input="updateMcOption(idx, oIdx, ($event.target as HTMLInputElement).value)"
            type="text"
            class="flex-1 px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
          />
          <button
            v-if="ex.options.length > 2"
            @click="removeMcOption(idx, oIdx)"
            class="p-1.5 text-rose-500 hover:bg-rose-50 rounded-lg cursor-pointer"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <!-- Fill in Blank Fields -->
      <div v-else-if="ex.type === 'fill_blank'" class="space-y-2.5">
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Sentence with blanks (use <code class="px-1 bg-slate-100 rounded">___</code> for each blank)
          </label>
          <input
            :value="getFillTemplate(ex)"
            @input="updateFillTemplate(idx, ($event.target as HTMLInputElement).value)"
            type="text"
            class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
          />
        </div>
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2.5">
          <div>
            <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
              Correct Answers (comma-separated, {{ Math.max(1, ex.sentence_parts.length - 1) }} blank(s))
            </label>
            <input
              :value="ex.correct_answers.join(', ')"
              @change="updateFillAnswersCsv(idx, ($event.target as HTMLInputElement).value)"
              type="text"
              class="w-full px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
            />
          </div>
          <div>
            <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
              Word Bank Choices (comma-separated)
            </label>
            <input
              :value="ex.word_bank.join(', ')"
              @change="updateFillBankCsv(idx, ($event.target as HTMLInputElement).value)"
              type="text"
              class="w-full px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
            />
          </div>
        </div>
      </div>

      <!-- Match Pairs Fields -->
      <div v-else-if="ex.type === 'match_pairs'" class="space-y-2">
        <div class="flex items-center justify-between">
          <label class="text-[11px] font-extrabold uppercase tracking-wide text-gray-500">
            Pairs (at least 2 distinct items per side)
          </label>
          <button
            @click="addPair(idx)"
            class="text-xs font-extrabold text-[#059669] hover:underline cursor-pointer"
          >
            + Add Pair
          </button>
        </div>
        <div v-for="(pair, pIdx) in ex.pairs" :key="pIdx" class="flex items-center gap-2">
          <input
            :value="pair.left"
            @input="updatePair(idx, pIdx, 'left', ($event.target as HTMLInputElement).value)"
            placeholder="Left term"
            class="flex-1 px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
          />
          <span class="text-gray-400 font-bold">↔</span>
          <input
            :value="pair.right"
            @input="updatePair(idx, pIdx, 'right', ($event.target as HTMLInputElement).value)"
            placeholder="Matching right side"
            class="flex-1 px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
          />
          <button
            v-if="ex.pairs.length > 2"
            @click="removePair(idx, pIdx)"
            class="p-1.5 text-rose-500 hover:bg-rose-50 rounded-lg cursor-pointer"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <!-- Order Sequence Fields -->
      <div v-else-if="ex.type === 'order_sequence'">
        <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
          Items in Correct Top-to-Bottom Order (one item per line, min 2)
        </label>
        <textarea
          :value="ex.items.join('\n')"
          @input="updateOrderItemsLines(idx, ($event.target as HTMLTextAreaElement).value)"
          rows="4"
          class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
        />
      </div>

      <!-- True / False Spot Fields -->
      <div v-else-if="ex.type === 'true_false_spot'" class="space-y-2.5">
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Statement to Evaluate *
          </label>
          <textarea
            :value="ex.statement"
            @input="patchExercise(idx, { statement: ($event.target as HTMLTextAreaElement).value })"
            rows="2"
            class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
          />
        </div>
        <div class="flex flex-wrap items-center gap-3">
          <label class="inline-flex items-center gap-1.5 text-xs font-extrabold cursor-pointer">
            <input
              type="radio"
              :name="`tf-${ex.id}`"
              :checked="ex.is_true"
              @change="patchExercise(idx, { is_true: true, flawed_segment: null, correction: null })"
              class="accent-[#10B981]"
            />
            Statement is TRUE
          </label>
          <label class="inline-flex items-center gap-1.5 text-xs font-extrabold cursor-pointer">
            <input
              type="radio"
              :name="`tf-${ex.id}`"
              :checked="!ex.is_true"
              @change="
                patchExercise(idx, {
                  is_true: false,
                  flawed_segment: ex.flawed_segment || 'incorrect part',
                  correction: ex.correction || 'accurate fact',
                })
              "
              class="accent-rose-500"
            />
            Statement is FALSE
          </label>
        </div>
        <div v-if="!ex.is_true" class="grid grid-cols-1 sm:grid-cols-2 gap-2">
          <input
            :value="ex.flawed_segment ?? ''"
            @input="patchExercise(idx, { flawed_segment: ($event.target as HTMLInputElement).value })"
            placeholder="Flawed phrase in statement *"
            class="px-3 py-1.5 rounded-xl border-2 border-rose-200 text-xs font-bold"
          />
          <input
            :value="ex.correction ?? ''"
            @input="patchExercise(idx, { correction: ($event.target as HTMLInputElement).value })"
            placeholder="Accurate correction *"
            class="px-3 py-1.5 rounded-xl border-2 border-emerald-200 text-xs font-bold"
          />
        </div>
      </div>

      <!-- Guided Activity Fields -->
      <div v-else-if="ex.type === 'guided_activity'" class="space-y-2.5">
        <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
          <input
            :value="ex.category"
            @input="patchExercise(idx, { category: ($event.target as HTMLInputElement).value })"
            placeholder="Category (e.g. coding, drill, reflection)"
            class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-xs font-bold"
          />
          <input
            :value="ex.language ?? ''"
            @input="patchExercise(idx, { language: ($event.target as HTMLInputElement).value || null })"
            placeholder="Language (optional)"
            class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-xs font-bold"
          />
          <input
            :value="ex.estimated_minutes ?? 5"
            @input="
              patchExercise(idx, {
                estimated_minutes: Number(($event.target as HTMLInputElement).value) || 5,
              })
            "
            type="number"
            min="1"
            max="60"
            placeholder="Minutes"
            class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-xs font-bold"
          />
        </div>
        <textarea
          :value="ex.instruction"
          @input="patchExercise(idx, { instruction: ($event.target as HTMLTextAreaElement).value })"
          rows="2"
          placeholder="Activity instructions *"
          class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
        />
        <textarea
          :value="ex.steps.join('\n')"
          @input="updateGuidedStepsLines(idx, ($event.target as HTMLTextAreaElement).value)"
          rows="3"
          placeholder="Checklist steps (one per line)"
          class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-xs font-semibold"
        />
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
          <textarea
            :value="ex.starter_code ?? ''"
            @input="
              patchExercise(idx, {
                starter_code: ($event.target as HTMLTextAreaElement).value || null,
              })
            "
            rows="3"
            placeholder="Starter code (optional)"
            class="w-full px-3 py-2 rounded-xl border border-slate-700 bg-slate-900 text-emerald-300 font-mono text-xs"
          />
          <textarea
            :value="ex.expected_output ?? ''"
            @input="
              patchExercise(idx, {
                expected_output: ($event.target as HTMLTextAreaElement).value || null,
              })
            "
            rows="3"
            placeholder="Expected output / goal (optional)"
            class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-xs font-mono"
          />
        </div>
      </div>

      <!-- Explanation & Hint (shared across all 6 exercise types) -->
      <div class="grid grid-cols-1 md:grid-cols-2 gap-2.5 pt-1">
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Answer Explanation *
          </label>
          <input
            :value="ex.explanation"
            @input="patchExercise(idx, { explanation: ($event.target as HTMLInputElement).value })"
            type="text"
            placeholder="Why this answer is right"
            class="w-full px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-xs font-semibold"
          />
        </div>
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Hint (Optional)
          </label>
          <input
            :value="ex.hint ?? ''"
            @input="patchExercise(idx, { hint: ($event.target as HTMLInputElement).value || null })"
            type="text"
            placeholder="Nudge for stuck learners"
            class="w-full px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-xs font-semibold"
          />
        </div>
      </div>
    </div>

    <MediaPickerModal
      v-if="mediaPickerExIdx"
      :media-kind="mediaPickerExIdx.kind"
      @close="mediaPickerExIdx = null"
      @select="handleMediaPicked"
    />
  </div>
</template>
