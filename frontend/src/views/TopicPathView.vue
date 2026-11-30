<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { ArrowLeft, Share2, Code2, RotateCcw, Trophy, Gem, FileText, Globe, Hash, Plus, X, Sparkles } from 'lucide-vue-next';
import WindingPath from '../components/WindingPath.vue';
import ShareTopicModal from '../components/ShareTopicModal.vue';
import JsonInspectorModal from '../components/JsonInspectorModal.vue';
import ImproveTopicModal from '../components/ImproveTopicModal.vue';
import SproutMascot from '../components/SproutMascot.vue';
import AiTutorBubble from '../components/AiTutorBubble.vue';
import TopicAnimatedBackground from '../components/TopicAnimatedBackground.vue';
import { useTopicsStore } from '../stores/topics';
import { useAudioStore } from '../stores/audio';
import { useAuthStore } from '../stores/auth';
import type { LevelDto } from '../types';

const route = useRoute();
const router = useRouter();
const topicsStore = useTopicsStore();
const audio = useAudioStore();
const auth = useAuthStore();

const topicId = computed(() => route.params.id as string);
const shareOpen = ref(false);
const jsonOpen = ref(false);
const improveOpen = ref(false);
const improvedBanner = ref('');
const editingTags = ref(false);
const newTagInput = ref('');
const savingTags = ref(false);
const publishing = ref(false);
let pollTimer: number | null = null;

const hasPendingGeneration = computed(() => {
  const t = topicsStore.currentTopic;
  if (!t) return false;
  return t.units.some(
    (u) =>
      u.generation_status === 'pending' ||
      u.generation_status === 'generating' ||
      u.levels.some((l) => l.image_status === 'pending'),
  );
});

async function loadAndSchedulePoll() {
  const prevReadyCount =
    topicsStore.currentTopic?.units.filter((u) => u.generation_status === 'ready').length ?? 0;

  await topicsStore.fetchTopic(topicId.value);

  const nextReadyCount =
    topicsStore.currentTopic?.units.filter((u) => u.generation_status === 'ready').length ?? 0;
  if (prevReadyCount > 0 && nextReadyCount > prevReadyCount) {
    audio.sfx.playUnitReady();
  }

  if (hasPendingGeneration.value) {
    pollTimer = window.setTimeout(loadAndSchedulePoll, 3500);
  }
}

onMounted(() => {
  loadAndSchedulePoll();
});

onUnmounted(() => {
  if (pollTimer) clearTimeout(pollTimer);
});

function playLevel(level: LevelDto) {
  audio.sfx.playClick();
  router.push(`/topics/${topicId.value}/play/${level.id}`);
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

async function retryUnit(unitId: string) {
  audio.sfx.playClick();
  await topicsStore.retryUnit(topicId.value, unitId);
  if (!pollTimer) {
    pollTimer = window.setTimeout(loadAndSchedulePoll, 2500);
  }
}

async function togglePublish() {
  const t = topicsStore.currentTopic;
  if (!t || t.role !== 'owner' || publishing.value) return;
  publishing.value = true;
  try {
    await topicsStore.publishTopic(t.id, !t.is_public);
    audio.sfx.playCorrect(1);
  } finally {
    publishing.value = false;
  }
}

async function addTopicTag() {
  const t = topicsStore.currentTopic;
  const clean = newTagInput.value.trim().replace(/^#+/, '').replace(/\s+/g, ' ').toLowerCase();
  if (!t || !clean || clean.length > 32 || savingTags.value) return;
  if (t.tags.includes(clean)) {
    newTagInput.value = '';
    return;
  }
  savingTags.value = true;
  try {
    await topicsStore.updateTopicTags(t.id, [...t.tags, clean]);
    newTagInput.value = '';
    audio.sfx.playSelect();
  } finally {
    savingTags.value = false;
  }
}

async function removeTopicTag(tag: string) {
  const t = topicsStore.currentTopic;
  if (!t || savingTags.value) return;
  savingTags.value = true;
  try {
    await topicsStore.updateTopicTags(
      t.id,
      t.tags.filter((x) => x !== tag),
    );
    audio.sfx.playClick();
  } finally {
    savingTags.value = false;
  }
}
</script>

<template>
  <div class="relative min-h-[calc(100vh-4rem)]">
    <TopicAnimatedBackground
      :accent-color="topicsStore.currentTopic?.accent_color"
      :icon-emoji="topicsStore.currentTopic?.icon_emoji"
    />

    <div class="relative z-10 max-w-5xl mx-auto px-4 py-5 sm:py-6 pb-24 sm:pb-10">
      <div v-if="!topicsStore.currentTopic" class="py-16 text-center space-y-3">
        <div class="flex justify-center">
          <SproutMascot mood="thinking" :size="88" />
        </div>
        <p class="font-bold text-gray-500">Loading your quest...</p>
      </div>

      <div v-else class="space-y-5 sm:space-y-6">
        <div class="flex flex-wrap items-center justify-between gap-2 sm:gap-3">
          <RouterLink
            to="/"
            @click="audio.sfx.playClick()"
            class="inline-flex items-center gap-2 text-sm font-extrabold text-gray-500 hover:text-[#1E293B]"
          >
            <ArrowLeft class="w-4 h-4" />
            All Topics
          </RouterLink>

          <div class="flex flex-wrap items-center gap-2">
            <button
              v-if="topicsStore.currentTopic.role === 'owner' && auth.canUseAi"
              :disabled="topicsStore.currentTopic.generation_status === 'generating'"
              @click="improveOpen = true; audio.sfx.playClick()"
              class="btn-3d btn-white px-3 sm:px-3.5 py-2 text-xs text-violet-700"
              :title="topicsStore.currentTopic.generation_status === 'generating' ? 'Wait for topic generation to finish' : 'Prompt AI to suggest improvements'"
            >
              <Sparkles class="w-4 h-4 text-violet-600" />
              Improve with AI
            </button>
            <button
              @click="jsonOpen = true; audio.sfx.playClick()"
              class="btn-3d btn-white px-3 sm:px-3.5 py-2 text-xs"
            >
              <Code2 class="w-4 h-4" />
              Course JSON
            </button>
            <button
              v-if="topicsStore.currentTopic.role === 'owner'"
              :disabled="publishing"
              @click="togglePublish"
              class="btn-3d px-3 sm:px-3.5 py-2 text-xs"
              :class="topicsStore.currentTopic.is_public ? 'btn-green' : 'btn-white'"
              :title="topicsStore.currentTopic.is_public ? 'Published in Public Library (click to unpublish)' : 'Publish to Public Library'"
            >
              <Globe class="w-4 h-4" />
              {{ topicsStore.currentTopic.is_public ? 'Published' : 'Publish' }}
            </button>
            <button
              v-if="topicsStore.currentTopic.role === 'owner'"
              @click="shareOpen = true; audio.sfx.playClick()"
              class="btn-3d btn-blue px-3 sm:px-3.5 py-2 text-xs"
            >
              <Share2 class="w-4 h-4" />
              Share
            </button>
          </div>
        </div>

        <div
          v-if="improvedBanner"
          class="p-3.5 rounded-2xl bg-emerald-50 border-2 border-emerald-200 flex items-center justify-between gap-3 text-xs font-extrabold text-emerald-800"
        >
          <span class="flex items-center gap-2">
            <Sparkles class="w-4 h-4 text-emerald-600 shrink-0" />
            Topic updated: {{ improvedBanner }}
          </span>
          <button
            @click="improvedBanner = ''"
            class="p-1 rounded-lg hover:bg-emerald-100 text-emerald-600 cursor-pointer shrink-0"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 lg:gap-8">
          <!-- Main Winding Path -->
          <div class="lg:col-span-8">
            <WindingPath
              :units="topicsStore.currentTopic.units"
              :can-retry="auth.canUseAi"
              @play="playLevel"
              @retry-unit="retryUnit"
            />
          </div>

          <!-- Right Stats Sidebar (shown above path on mobile) -->
          <aside class="lg:col-span-4 order-first lg:order-last space-y-5">
            <div class="card-chunky p-4 sm:p-5 space-y-4 lg:sticky lg:top-24">
            <div class="flex items-center gap-3">
              <div
                class="w-14 h-14 rounded-2xl flex items-center justify-center text-3xl shrink-0"
                :style="{ backgroundColor: topicsStore.currentTopic.accent_color + '22' }"
              >
                {{ topicsStore.currentTopic.icon_emoji }}
              </div>
              <div>
                <h1 class="font-display text-xl font-bold leading-tight">
                  {{ topicsStore.currentTopic.title }}
                </h1>
                <span class="text-xs font-extrabold uppercase text-gray-400">
                  {{ topicsStore.currentTopic.difficulty }}
                </span>
              </div>
            </div>

            <p class="text-sm font-semibold text-gray-600">
              {{ topicsStore.currentTopic.description }}
            </p>

            <!-- Tags -->
            <div class="space-y-2">
              <div class="flex items-center justify-between">
                <span class="text-xs font-extrabold uppercase tracking-wide text-gray-400">
                  Tags
                </span>
                <button
                  v-if="topicsStore.currentTopic.role === 'owner'"
                  @click="editingTags = !editingTags; audio.sfx.playClick()"
                  class="text-xs font-extrabold text-sky-600 hover:underline cursor-pointer"
                >
                  {{ editingTags ? 'Done' : 'Edit tags' }}
                </button>
              </div>
              <div class="flex flex-wrap gap-1.5">
                <span
                  v-for="tag in topicsStore.currentTopic.tags"
                  :key="tag"
                  class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full bg-slate-100 text-slate-700 text-xs font-extrabold"
                >
                  <Hash class="w-3 h-3 text-slate-400" />
                  {{ tag }}
                  <button
                    v-if="editingTags && topicsStore.currentTopic.role === 'owner'"
                    :disabled="savingTags"
                    @click="removeTopicTag(tag)"
                    class="ml-0.5 text-slate-400 hover:text-rose-600 cursor-pointer"
                    title="Remove tag"
                  >
                    <X class="w-3 h-3" />
                  </button>
                </span>
                <span
                  v-if="!topicsStore.currentTopic.tags.length && !editingTags"
                  class="text-xs font-semibold text-gray-400"
                >
                  No tags yet
                </span>
              </div>
              <form
                v-if="editingTags && topicsStore.currentTopic.role === 'owner'"
                @submit.prevent="addTopicTag"
                class="flex gap-1.5 pt-1"
              >
                <input
                  v-model="newTagInput"
                  type="text"
                  placeholder="Add a tag..."
                  class="flex-1 min-w-0 px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-xs font-bold"
                />
                <button
                  type="submit"
                  :disabled="savingTags"
                  class="btn-3d btn-green px-2.5 py-1.5 text-xs shrink-0"
                >
                  <Plus class="w-3.5 h-3.5" />
                </button>
              </form>
            </div>

            <div class="grid grid-cols-2 gap-3 pt-1">
              <div class="p-3 rounded-2xl bg-sky-50 border border-sky-200">
                <div class="flex items-center gap-1.5 text-sky-600 font-extrabold text-xs">
                  <Gem class="w-4 h-4" />
                  Topic XP
                </div>
                <div class="font-display text-2xl font-bold text-sky-900 mt-0.5">
                  {{ topicsStore.currentTopic.enrollment_xp }}
                </div>
              </div>

              <div class="p-3 rounded-2xl bg-amber-50 border border-amber-200">
                <div class="flex items-center gap-1.5 text-amber-600 font-extrabold text-xs">
                  <Trophy class="w-4 h-4" />
                  Total Score
                </div>
                <div class="font-display text-2xl font-bold text-amber-900 mt-0.5">
                  {{ topicsStore.currentTopic.enrollment_score }}
                </div>
              </div>
            </div>

            <div
              v-if="topicsStore.currentTopic.documents?.length"
              class="p-3.5 rounded-2xl bg-emerald-50/80 border border-emerald-200 space-y-2"
            >
              <div class="flex items-center justify-between gap-2">
                <div class="flex items-center gap-1.5 text-xs font-extrabold uppercase tracking-wide text-[#059669]">
                  <FileText class="w-3.5 h-3.5" />
                  Source Documents
                </div>
                <span class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#065F46] text-[10px] font-extrabold uppercase">
                  Document-grounded
                </span>
              </div>
              <ul class="space-y-1">
                <li
                  v-for="doc in topicsStore.currentTopic.documents"
                  :key="doc.id"
                  class="flex items-center justify-between gap-2 text-xs font-bold text-slate-700"
                >
                  <span class="truncate">{{ doc.filename }}</span>
                  <span class="text-[11px] text-slate-500 shrink-0">{{ formatBytes(doc.size_bytes) }}</span>
                </li>
              </ul>
            </div>

            <RouterLink
              v-if="topicsStore.currentTopic.due_mistakes_count > 0"
              :to="`/topics/${topicId}/review`"
              @click="audio.sfx.playClick()"
              class="btn-3d btn-red w-full py-3 text-xs"
            >
              <RotateCcw class="w-4 h-4" />
              Review {{ topicsStore.currentTopic.due_mistakes_count }} Due Mistake{{
                topicsStore.currentTopic.due_mistakes_count > 1 ? 's' : ''
              }}
            </RouterLink>
          </div>
        </aside>
        </div>
      </div>
    </div>

    <ShareTopicModal
      :open="shareOpen"
      :topic-id="topicId"
      :topic-title="topicsStore.currentTopic?.title || ''"
      :is-public="topicsStore.currentTopic?.is_public"
      @close="shareOpen = false"
    />

    <JsonInspectorModal
      :open="jsonOpen"
      :title="topicsStore.currentTopic?.title || 'course'"
      :data="topicsStore.currentTopic"
      @close="jsonOpen = false"
    />

    <ImproveTopicModal
      :open="improveOpen"
      :topic-id="topicId"
      :topic-title="topicsStore.currentTopic?.title || ''"
      :topic-emoji="topicsStore.currentTopic?.icon_emoji"
      @close="improveOpen = false"
      @applied="(summary) => { improvedBanner = summary; }"
    />

    <AiTutorBubble
      v-if="auth.canUseAi && topicsStore.currentTopic"
      :topic-id="topicId"
      :topic-title="topicsStore.currentTopic.title"
      :step-context="{ kind: 'topic', label: 'Course Overview' }"
    />
  </div>
</template>
