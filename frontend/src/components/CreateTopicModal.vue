<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from 'vue';
import {
  Sparkles,
  X,
  AlertCircle,
  Upload,
  FileText,
  CheckCircle2,
  Hash,
  Globe,
  ShieldCheck,
  Loader2,
  AlertTriangle,
  XCircle,
  ArrowLeft,
} from 'lucide-vue-next';
import SproutMascot from './SproutMascot.vue';
import { useTopicsStore } from '../stores/topics';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type {
  ActivityMode,
  GenerationJobSnapshot,
  LearnerAgeBand,
  TopicDocumentUploadInput,
} from '../types';

const MAX_FILES = 5;
const MAX_FILE_BYTES = 10 * 1024 * 1024;
const MAX_TOTAL_BYTES = 12 * 1024 * 1024;

const ACCEPTED_FILE_TYPES =
  '.pdf,.txt,.md,.markdown,.csv,.tsv,.json,.yaml,.yml,.xml,.html,.htm,.css,.js,.mjs,.cjs,.ts,.tsx,.jsx,.py,.rs,.go,.java,.kt,.swift,.c,.h,.cpp,.hpp,.cs,.rb,.php,.sh,.bash,.zsh,.sql,.toml,.ini,.cfg,.tex,.org,.rst,.log,.png,.jpg,.jpeg,.webp';

const props = defineProps<{
  open: boolean;
  initialPrompt?: string;
  initialFiles?: File[];
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'created', topicId: string): void;
}>();

const topicsStore = useTopicsStore();
const auth = useAuthStore();
const audio = useAudioStore();

const prompt = ref('');
const difficulty = ref<'beginner' | 'intermediate' | 'advanced'>('beginner');
const ageBand = ref<LearnerAgeBand>(auth.user?.learner_age_band || 'general');
const activityMode = ref<ActivityMode>('auto');

const ageBandOptions: { value: LearnerAgeBand; label: string }[] = [
  { value: 'ages_6_8', label: 'Ages 6–8' },
  { value: 'ages_9_11', label: 'Ages 9–11' },
  { value: 'ages_12_14', label: 'Ages 12–14' },
  { value: 'general', label: 'General' },
];
const learningGoal = ref('');
const unitsCount = ref(3);
const tags = ref<string[]>([]);
const tagInput = ref('');
const isPublic = ref(false);
const attachedFiles = ref<File[]>([]);
const isDragging = ref(false);
const fileInputRef = ref<HTMLInputElement | null>(null);
const loading = ref(false);
const errorMsg = ref('');
const jobSnapshot = ref<GenerationJobSnapshot | null>(null);
let pollTimer: number | null = null;

function stopPolling() {
  if (pollTimer !== null) {
    clearTimeout(pollTimer);
    pollTimer = null;
  }
}

onUnmounted(() => {
  stopPolling();
});

const activityOptions: { value: ActivityMode; label: string; hint: string }[] = [
  {
    value: 'auto',
    label: 'Balanced',
    hint: 'Quizzes plus hands-on exercise or programming activities when helpful.',
  },
  {
    value: 'hands_on',
    label: 'Hands-on',
    hint: 'Every level includes practical exercise or coding instructions with a Done button.',
  },
  {
    value: 'quiz_only',
    label: 'Quizzes Only',
    hint: 'Interactive recall quizzes only (multiple choice, fill-in, matching, ordering).',
  },
];

const selectedActivityHint = computed(
  () => activityOptions.find((o) => o.value === activityMode.value)?.hint || '',
);

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      stopPolling();
      jobSnapshot.value = null;
      loading.value = false;
      prompt.value = props.initialPrompt || '';
      ageBand.value = auth.user?.learner_age_band || 'general';
      tags.value = [];
      tagInput.value = '';
      isPublic.value = false;
      attachedFiles.value = [];
      if (props.initialFiles?.length) {
        addFiles(props.initialFiles);
      }
      errorMsg.value = '';
    } else {
      stopPolling();
    }
  },
);

function addTagsFromInput() {
  const parts = tagInput.value
    .split(',')
    .map((s) => s.trim().replace(/^#+/, '').replace(/\s+/g, ' ').toLowerCase())
    .filter((s) => s.length > 0 && s.length <= 32);
  for (const t of parts) {
    if (tags.value.length >= 8) break;
    if (!tags.value.includes(t)) {
      tags.value.push(t);
    }
  }
  tagInput.value = '';
}

function removeTag(tag: string) {
  audio.sfx.playClick();
  tags.value = tags.value.filter((t) => t !== tag);
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

function addFiles(incoming: FileList | File[]) {
  errorMsg.value = '';
  const next = [...attachedFiles.value];

  for (const file of Array.from(incoming)) {
    if (next.length >= MAX_FILES) {
      errorMsg.value = `You can attach up to ${MAX_FILES} files per topic.`;
      break;
    }
    if (file.size === 0) {
      errorMsg.value = `"${file.name}" is empty and cannot be uploaded.`;
      continue;
    }
    if (file.size > MAX_FILE_BYTES) {
      errorMsg.value = `"${file.name}" exceeds the 10 MB per-file limit.`;
      continue;
    }
    const alreadyAdded = next.some((f) => f.name === file.name && f.size === file.size);
    if (alreadyAdded) continue;

    const totalSize = next.reduce((sum, f) => sum + f.size, 0) + file.size;
    if (totalSize > MAX_TOTAL_BYTES) {
      errorMsg.value = 'Combined uploaded files cannot exceed 12 MB.';
      break;
    }
    next.push(file);
  }

  attachedFiles.value = next;
}

function onFileSelected(e: Event) {
  const input = e.target as HTMLInputElement;
  if (input.files?.length) {
    addFiles(input.files);
    audio.sfx.playSelect();
  }
  input.value = '';
}

function onDropFiles(e: DragEvent) {
  isDragging.value = false;
  if (e.dataTransfer?.files?.length) {
    addFiles(e.dataTransfer.files);
    audio.sfx.playSelect();
  }
}

function removeFile(index: number) {
  audio.sfx.playClick();
  attachedFiles.value = attachedFiles.value.filter((_, idx) => idx !== index);
}

function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === 'string' ? reader.result : '';
      const commaIdx = result.indexOf(',');
      if (commaIdx === -1) {
        reject(new Error(`Could not encode "${file.name}".`));
        return;
      }
      resolve(result.slice(commaIdx + 1));
    };
    reader.onerror = () => reject(new Error(`Failed to read "${file.name}".`));
    reader.readAsDataURL(file);
  });
}

function backToEdit() {
  stopPolling();
  loading.value = false;
  jobSnapshot.value = null;
}

function formatElapsed(ms: number | null): string {
  if (ms == null) return '';
  if (ms < 1000) return `${ms}ms`;
  return `${(ms / 1000).toFixed(1)}s`;
}

async function pollJob(jobId: string) {
  try {
    const snap = await topicsStore.getTopicGenerationJob(jobId);
    jobSnapshot.value = snap;

    if (snap.status === 'completed' && snap.topic_id) {
      stopPolling();
      audio.sfx.playUnitReady();
      await topicsStore.fetchHomeData();
      window.setTimeout(() => {
        const tid = snap.topic_id!;
        loading.value = false;
        jobSnapshot.value = null;
        emit('created', tid);
      }, 600);
      return;
    }

    if (snap.status === 'failed') {
      stopPolling();
      audio.sfx.playWrong();
      return;
    }

    pollTimer = window.setTimeout(() => {
      void pollJob(jobId);
    }, 900);
  } catch (err) {
    stopPolling();
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Lost connection while tracking progress';
    loading.value = false;
    jobSnapshot.value = null;
  }
}

async function submit() {
  const cleanPrompt = prompt.value.trim();
  if (attachedFiles.value.length === 0 && cleanPrompt.length < 3) {
    errorMsg.value =
      'Tell Sprout what you want to learn (at least 3 characters) or upload a source document.';
    return;
  }

  audio.sfx.playClick();
  stopPolling();
  loading.value = true;
  errorMsg.value = '';
  jobSnapshot.value = null;
  try {
    const documents: TopicDocumentUploadInput[] = await Promise.all(
      attachedFiles.value.map(async (file) => ({
        filename: file.name,
        mime_type: file.type || 'application/octet-stream',
        content_base64: await fileToBase64(file),
      })),
    );

    if (tagInput.value.trim()) {
      addTagsFromInput();
    }

    const initial = await topicsStore.startTopicGenerationJob({
      prompt: cleanPrompt,
      difficulty: difficulty.value,
      age_band: ageBand.value,
      learning_goal: learningGoal.value.trim() || 'Deep understanding and long-term recall',
      units_count: unitsCount.value,
      activity_mode: activityMode.value,
      tags: tags.value,
      is_public: isPublic.value,
      documents,
    });
    jobSnapshot.value = initial;
    pollTimer = window.setTimeout(() => {
      void pollJob(initial.job_id);
    }, 850);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to start course generation';
    loading.value = false;
    jobSnapshot.value = null;
  }
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-xs"
  >
    <div class="card-chunky w-full max-w-lg max-h-[90dvh] overflow-y-auto p-5 sm:p-6 relative">
      <button
        v-if="!loading || jobSnapshot?.status === 'failed'"
        @click="backToEdit(); emit('close')"
        class="absolute top-4 right-4 p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer"
      >
        <X class="w-5 h-5" />
      </button>

      <div v-if="loading" class="py-4 space-y-5">
        <div class="flex items-center gap-3.5">
          <SproutMascot
            :mood="jobSnapshot?.status === 'failed' ? 'encouraging' : jobSnapshot?.status === 'completed' ? 'celebrating' : 'thinking'"
            :size="72"
            class="shrink-0"
          />
          <div class="min-w-0 flex-1">
            <div class="flex items-center justify-between gap-2">
              <h3 class="font-display text-xl font-bold text-[#1E293B]">
                {{
                  jobSnapshot?.status === 'failed'
                    ? 'Generation Stopped'
                    : jobSnapshot?.status === 'completed'
                      ? 'Course Ready!'
                      : attachedFiles.length > 0
                        ? 'Studying Your Files...'
                        : 'Crafting Your Quest...'
                }}
              </h3>
              <span
                class="text-xs font-extrabold px-2.5 py-1 rounded-full shrink-0"
                :class="
                  jobSnapshot?.status === 'failed'
                    ? 'bg-rose-100 text-rose-700'
                    : 'bg-emerald-100 text-[#065F46]'
                "
              >
                {{ jobSnapshot?.progress_percent ?? 8 }}%
              </span>
            </div>
            <p class="text-xs font-semibold text-gray-500 mt-0.5">
              Guard · Learn · Review · Score pipeline
            </p>
            <div class="mt-2.5 h-2.5 w-full rounded-full bg-slate-100 overflow-hidden border border-slate-200">
              <div
                class="h-full rounded-full transition-all duration-500"
                :class="jobSnapshot?.status === 'failed' ? 'bg-rose-500' : 'bg-[#10B981]'"
                :style="{ width: `${jobSnapshot?.progress_percent ?? 8}%` }"
              />
            </div>
          </div>
        </div>

        <!-- Live Stepper -->
        <div class="space-y-2.5">
          <div
            v-for="(step, idx) in (jobSnapshot?.steps ?? [
              { key: 'guard', label: 'Guard', status: 'in_progress', detail: 'Validating files & checking topic relevance...', elapsed_ms: null },
              { key: 'learn', label: 'Learn', status: 'pending', detail: 'Generating course roadmap & Unit 1 lessons', elapsed_ms: null },
              { key: 'review', label: 'Review', status: 'pending', detail: 'Auditing accuracy, grounding & exercise structure', elapsed_ms: null },
              { key: 'score', label: 'Score', status: 'pending', detail: 'Scoring quality rubric & verifying pass threshold', elapsed_ms: null },
              { key: 'save', label: 'Finalize', status: 'pending', detail: 'Saving quest path, 3D island & queueing Units 2+', elapsed_ms: null },
            ])"
            :key="step.key"
            class="flex items-start gap-3 p-3 rounded-2xl border-2 transition-all"
            :class="
              step.status === 'in_progress'
                ? 'border-[#0EA5E9] bg-sky-50/70'
                : step.status === 'done'
                  ? 'border-emerald-200 bg-emerald-50/50'
                  : step.status === 'warning'
                    ? 'border-amber-200 bg-amber-50/70'
                    : step.status === 'failed'
                      ? 'border-rose-300 bg-rose-50'
                      : 'border-slate-200 bg-slate-50/60 opacity-70'
            "
          >
            <div class="mt-0.5 shrink-0">
              <Loader2 v-if="step.status === 'in_progress'" class="w-5 h-5 text-[#0EA5E9] animate-spin" />
              <CheckCircle2 v-else-if="step.status === 'done'" class="w-5 h-5 text-[#10B981]" />
              <AlertTriangle v-else-if="step.status === 'warning'" class="w-5 h-5 text-amber-500" />
              <XCircle v-else-if="step.status === 'failed'" class="w-5 h-5 text-rose-500" />
              <span
                v-else
                class="w-5 h-5 rounded-full border-2 border-slate-300 bg-white flex items-center justify-center text-[10px] font-extrabold text-slate-400"
              >
                {{ idx + 1 }}
              </span>
            </div>

            <div class="min-w-0 flex-1">
              <div class="flex items-center justify-between gap-2">
                <span class="text-sm font-extrabold text-[#1E293B]">{{ step.label }}</span>
                <span v-if="step.elapsed_ms != null" class="text-[11px] font-bold text-slate-400">
                  {{ formatElapsed(step.elapsed_ms) }}
                </span>
              </div>
              <p class="text-xs font-semibold text-slate-600 mt-0.5 break-words">
                {{ step.detail }}
              </p>
            </div>
          </div>
        </div>

        <!-- Quality Score Card -->
        <div
          v-if="jobSnapshot?.quality_report"
          class="p-3.5 rounded-2xl bg-emerald-50 border-2 border-emerald-200 space-y-2"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="inline-flex items-center gap-1.5 text-xs font-extrabold uppercase tracking-wide text-[#065F46]">
              <ShieldCheck class="w-4 h-4 text-[#10B981]" />
              Unit 1 Quality Score
            </span>
            <span class="px-2.5 py-0.5 rounded-full bg-white border border-emerald-200 text-xs font-extrabold text-[#059669]">
              {{ jobSnapshot.quality_report.overall_score }}/100
              {{ jobSnapshot.quality_report.retried ? '· Auto-repaired' : '· Verified' }}
            </span>
          </div>
          <div class="grid grid-cols-4 gap-1.5 text-center">
            <div class="px-2 py-1 rounded-xl bg-white/90 border border-emerald-100">
              <div class="text-[10px] font-bold text-slate-400 uppercase">Relevance</div>
              <div class="text-xs font-extrabold text-slate-700">{{ jobSnapshot.quality_report.relevance_score }}%</div>
            </div>
            <div class="px-2 py-1 rounded-xl bg-white/90 border border-emerald-100">
              <div class="text-[10px] font-bold text-slate-400 uppercase">Grounding</div>
              <div class="text-xs font-extrabold text-slate-700">{{ jobSnapshot.quality_report.grounding_score }}%</div>
            </div>
            <div class="px-2 py-1 rounded-xl bg-white/90 border border-emerald-100">
              <div class="text-[10px] font-bold text-slate-400 uppercase">Pedagogy</div>
              <div class="text-xs font-extrabold text-slate-700">{{ jobSnapshot.quality_report.pedagogy_score }}%</div>
            </div>
            <div class="px-2 py-1 rounded-xl bg-white/90 border border-emerald-100">
              <div class="text-[10px] font-bold text-slate-400 uppercase">Safety</div>
              <div class="text-xs font-extrabold text-slate-700">{{ jobSnapshot.quality_report.safety_score }}%</div>
            </div>
          </div>
        </div>

        <!-- Failure recovery action -->
        <div v-if="jobSnapshot?.status === 'failed'" class="flex justify-end pt-1">
          <button type="button" @click="backToEdit" class="btn-3d btn-white px-4 py-2.5 text-xs">
            <ArrowLeft class="w-4 h-4" />
            Back to Edit
          </button>
        </div>
      </div>

      <form v-else @submit.prevent="submit" class="space-y-5">
        <div class="flex items-center gap-3">
          <SproutMascot mood="excited" :size="58" />
          <div>
            <h2 class="font-display text-2xl font-bold">New Learning Quest</h2>
            <p class="text-sm text-gray-500 font-semibold">
              AI builds interactive lessons, hands-on activities & memory hooks
            </p>
          </div>
        </div>

        <div
          v-if="errorMsg"
          class="flex items-start gap-2.5 p-3 rounded-2xl bg-rose-50 border-2 border-rose-200 text-rose-700 text-sm font-bold"
        >
          <AlertCircle class="w-5 h-5 shrink-0 mt-0.5" />
          <span>{{ errorMsg }}</span>
        </div>

        <!-- Upload Source Documents (on top of the prompt) -->
        <div class="space-y-2">
          <div class="flex items-center justify-between gap-2">
            <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500">
              Source Documents (Optional)
            </label>
            <span class="text-[11px] font-bold text-gray-400">
              PDF, Markdown, TXT, Code, CSV, Images (max {{ MAX_FILES }})
            </span>
          </div>

          <input
            ref="fileInputRef"
            type="file"
            multiple
            :accept="ACCEPTED_FILE_TYPES"
            class="hidden"
            @change="onFileSelected"
          />

          <div
            @click="fileInputRef?.click()"
            @dragover.prevent="isDragging = true"
            @dragleave.prevent="isDragging = false"
            @drop.prevent="onDropFiles"
            class="rounded-2xl border-2 border-dashed p-3.5 text-center cursor-pointer transition-colors"
            :class="
              isDragging
                ? 'border-[#10B981] bg-emerald-50'
                : 'border-[#CBD5E1] bg-slate-50/70 hover:border-[#10B981] hover:bg-emerald-50/40'
            "
          >
            <div class="flex items-center justify-center gap-2 text-sm font-bold text-gray-600">
              <Upload class="w-4 h-4 text-[#10B981]" />
              <span>Click or drop files here to ground the course</span>
            </div>
          </div>

          <div v-if="attachedFiles.length > 0" class="space-y-2">
            <div class="flex flex-wrap gap-2">
              <div
                v-for="(file, idx) in attachedFiles"
                :key="`${file.name}-${file.size}`"
                class="inline-flex items-center gap-2 px-3 py-1.5 rounded-xl bg-white border-2 border-emerald-200 text-xs font-bold text-[#065F46] max-w-full"
              >
                <FileText class="w-3.5 h-3.5 text-[#10B981] shrink-0" />
                <span class="truncate max-w-[180px]">{{ file.name }}</span>
                <span class="text-[11px] text-emerald-600 shrink-0">({{ formatSize(file.size) }})</span>
                <button
                  type="button"
                  @click.stop="removeFile(idx)"
                  class="p-0.5 rounded-md hover:bg-rose-50 text-gray-400 hover:text-rose-600 cursor-pointer"
                  title="Remove file"
                >
                  <X class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>

            <div class="flex items-start gap-2 p-2.5 rounded-2xl bg-emerald-50 border border-emerald-200 text-xs font-bold text-[#065F46]">
              <CheckCircle2 class="w-4 h-4 text-[#10B981] shrink-0 mt-0.5" />
              <span>
                Document-grounded mode: Sprout will build this course strictly from your uploaded file(s) instead of general knowledge.
              </span>
            </div>
          </div>
        </div>

        <div>
          <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
            {{
              attachedFiles.length > 0
                ? 'Focus Prompt (Optional — on top of your files)'
                : 'What do you want to learn?'
            }}
          </label>
          <input
            v-model="prompt"
            type="text"
            :required="attachedFiles.length === 0"
            :placeholder="
              attachedFiles.length > 0
                ? 'e.g., Focus on chapters 2–3, include Rust coding activities...'
                : 'e.g., Rust Ownership & Lifetimes, Bodyweight Strength, Music Theory...'
            "
            class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold text-base"
          />
        </div>

        <div>
          <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
            Reading & Age Level
          </label>
          <div class="grid grid-cols-2 sm:grid-cols-4 gap-1.5 sm:gap-2">
            <button
              v-for="opt in ageBandOptions"
              :key="opt.value"
              type="button"
              @click="ageBand = opt.value; audio.sfx.playSelect()"
              class="py-2 px-2 rounded-2xl border-2 font-extrabold text-xs cursor-pointer transition-all truncate"
              :class="
                ageBand === opt.value
                  ? 'border-[#8B5CF6] bg-purple-50 text-purple-800'
                  : 'border-[#E2E8F0] bg-white text-gray-600 hover:bg-gray-50'
              "
            >
              {{ opt.label }}
            </button>
          </div>
        </div>

        <div>
          <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
            Starting Level
          </label>
          <div class="grid grid-cols-3 gap-1.5 sm:gap-2">
            <button
              v-for="d in (['beginner', 'intermediate', 'advanced'] as const)"
              :key="d"
              type="button"
              @click="difficulty = d; audio.sfx.playSelect()"
              class="py-2.5 px-1.5 sm:px-3 rounded-2xl border-2 font-extrabold capitalize text-xs sm:text-sm cursor-pointer transition-all truncate"
              :class="
                difficulty === d
                  ? 'border-[#10B981] bg-green-50 text-[#059669]'
                  : 'border-[#E2E8F0] bg-white text-gray-600 hover:bg-gray-50'
              "
            >
              {{ d }}
            </button>
          </div>
        </div>

        <div>
          <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
            Activities Style
          </label>
          <div class="grid grid-cols-3 gap-1.5 sm:gap-2">
            <button
              v-for="opt in activityOptions"
              :key="opt.value"
              type="button"
              @click="activityMode = opt.value; audio.sfx.playSelect()"
              class="py-2.5 px-1.5 sm:px-3 rounded-2xl border-2 font-extrabold text-xs sm:text-sm cursor-pointer transition-all truncate"
              :class="
                activityMode === opt.value
                  ? 'border-[#0EA5E9] bg-sky-50 text-[#0369A1]'
                  : 'border-[#E2E8F0] bg-white text-gray-600 hover:bg-gray-50'
              "
            >
              {{ opt.label }}
            </button>
          </div>
          <p class="text-xs font-semibold text-gray-500 mt-1.5">
            {{ selectedActivityHint }}
          </p>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
              Units ({{ unitsCount }})
            </label>
            <input
              v-model.number="unitsCount"
              type="range"
              min="2"
              max="5"
              class="w-full accent-[#10B981]"
            />
            <div class="flex justify-between text-xs font-bold text-gray-400">
              <span>2 quick</span>
              <span>3 standard</span>
              <span>5 deep</span>
            </div>
          </div>

          <div>
            <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
              Goal (Optional)
            </label>
            <input
              v-model="learningGoal"
              type="text"
              placeholder="e.g., Build real apps"
              class="w-full px-3 py-2 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-semibold text-sm"
            />
          </div>
        </div>

        <!-- Tags & Public Library -->
        <div class="space-y-3 pt-1">
          <div>
            <div class="flex items-center justify-between mb-1.5">
              <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500">
                Tags (Optional)
              </label>
              <span class="text-[11px] font-bold text-gray-400">
                Auto-suggested if left blank
              </span>
            </div>
            <div class="flex gap-2">
              <div class="relative flex-1">
                <Hash class="w-4 h-4 text-gray-400 absolute left-3 top-1/2 -translate-y-1/2" />
                <input
                  v-model="tagInput"
                  type="text"
                  placeholder="Add tag (press Enter or comma)"
                  @keydown.enter.prevent="addTagsFromInput"
                  @keydown.,.prevent="addTagsFromInput"
                  class="w-full pl-9 pr-3 py-2 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-semibold text-sm"
                />
              </div>
              <button
                type="button"
                @click="addTagsFromInput"
                class="btn-3d btn-white px-3.5 py-2 text-xs shrink-0"
              >
                Add
              </button>
            </div>
            <div v-if="tags.length > 0" class="flex flex-wrap gap-1.5 mt-2">
              <span
                v-for="tag in tags"
                :key="tag"
                class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-emerald-50 border border-emerald-200 text-emerald-800 text-xs font-extrabold"
              >
                #{{ tag }}
                <button
                  type="button"
                  @click="removeTag(tag)"
                  class="text-emerald-600 hover:text-rose-600 cursor-pointer"
                >
                  <X class="w-3 h-3" />
                </button>
              </span>
            </div>
          </div>

          <label class="flex items-center justify-between p-3.5 rounded-2xl bg-slate-50 border-2 border-[#E2E8F0] cursor-pointer hover:border-[#10B981] transition-colors">
            <div class="flex items-center gap-2.5">
              <Globe class="w-4 h-4 text-[#10B981] shrink-0" />
              <div>
                <div class="text-sm font-extrabold text-[#1E293B]">Publish to Public Library</div>
                <div class="text-xs font-semibold text-gray-500">
                  Allow other learners to discover and add this course
                </div>
              </div>
            </div>
            <input
              v-model="isPublic"
              type="checkbox"
              class="w-5 h-5 accent-[#10B981] rounded cursor-pointer"
            />
          </label>
        </div>

        <div class="flex flex-col-reverse sm:flex-row sm:justify-end gap-2.5 sm:gap-3 pt-2">
          <button type="button" @click="emit('close')" class="btn-3d btn-white px-5 py-3 text-sm w-full sm:w-auto">
            Cancel
          </button>
          <button type="submit" class="btn-3d btn-green px-6 py-3 text-sm w-full sm:w-auto">
            <Sparkles class="w-4 h-4" />
            Generate Course
          </button>
        </div>
      </form>
    </div>
  </div>
</template>
