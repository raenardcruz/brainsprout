<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { Sparkles, RotateCcw, Users, Link2, AlertTriangle, Plus, Lock, Paperclip, Compass, Pencil, FileJson, Upload, X } from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import SproutMascot from '../components/SproutMascot.vue';
import TopicCard from '../components/TopicCard.vue';
import CreateTopicModal from '../components/CreateTopicModal.vue';
import ShareTopicModal from '../components/ShareTopicModal.vue';
import { useTopicsStore } from '../stores/topics';
import { useSettingsStore } from '../stores/settings';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type { TopicSummary } from '../types';

const router = useRouter();
const topicsStore = useTopicsStore();
const settingsStore = useSettingsStore();
const auth = useAuthStore();
const audio = useAudioStore();

const heroPrompt = ref('');
const heroFiles = ref<File[]>([]);
const heroFileInputRef = ref<HTMLInputElement | null>(null);
const createModalOpen = ref(false);
const createInitialPrompt = ref('');
const createInitialFiles = ref<File[]>([]);
const shareTarget = ref<TopicSummary | null>(null);
const shareCodeInput = ref('');

const starterIdeas = [
  'Rust Ownership & Lifetimes',
  'Japanese Hiragana & Daily Phrases',
  'Cellular Biology & DNA',
  'Personal Finance & Compound Investing',
];

const myTopics = computed(() => topicsStore.topics.filter((t) => t.role === 'owner'));
const sharedTopics = computed(() =>
  topicsStore.topics.filter((t) => t.role === 'shared' || t.role === 'assigned'),
);

onMounted(async () => {
  await Promise.all([auth.fetchMe(), topicsStore.fetchHomeData(), settingsStore.fetchAll()]);
});

function openTopic(id: string) {
  audio.sfx.playClick();
  if (!auth.canUseQuestPath && auth.canUseIslandMode) {
    router.push(`/topics/${id}/island`);
  } else {
    router.push(`/topics/${id}`);
  }
}

function openCreate(prefill?: string, files?: File[]) {
  if (!auth.canCreateLessons || !auth.canUseAi) return;
  audio.sfx.playClick();
  createInitialPrompt.value = prefill ?? heroPrompt.value.trim();
  createInitialFiles.value = files ?? heroFiles.value;
  createModalOpen.value = true;
}

function onHeroFilesSelected(e: Event) {
  const input = e.target as HTMLInputElement;
  if (input.files?.length) {
    const picked = Array.from(input.files);
    heroFiles.value = picked;
    openCreate(undefined, picked);
  }
  input.value = '';
}

function onTopicCreated(topicId: string) {
  createModalOpen.value = false;
  heroPrompt.value = '';
  heroFiles.value = [];
  createInitialFiles.value = [];
  router.push(`/topics/${topicId}`);
}

async function handleDelete(topic: TopicSummary) {
  const msg =
    topic.role === 'owner'
      ? `Delete "${topic.title}" permanently?`
      : `Remove shared topic "${topic.title}" from your home page?`;
  if (!window.confirm(msg)) return;
  audio.sfx.playClick();
  await topicsStore.deleteOrLeaveTopic(topic.id);
}

async function acceptInvite(shareId: string) {
  audio.sfx.playCorrect(1);
  const topicId = await topicsStore.acceptInvite(shareId);
  router.push(`/topics/${topicId}`);
}

function joinByCode() {
  const raw = shareCodeInput.value.trim();
  if (!raw) return;
  const code = raw.includes('/share/') ? raw.split('/share/').pop() || raw : raw;
  audio.sfx.playClick();
  router.push(`/share/${code.trim()}`);
}

const importModalOpen = ref(false);
const importJsonText = ref('');
const importError = ref('');
const importingJson = ref(false);

async function onImportFileChange(e: Event) {
  const input = e.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  importJsonText.value = await file.text();
  input.value = '';
}

async function submitImportJson() {
  if (!importJsonText.value.trim() || importingJson.value) return;
  importingJson.value = true;
  importError.value = '';
  try {
    const parsed = JSON.parse(importJsonText.value);
    const created = await apiRequest<{ id: string }>('/topics/import-json', {
      method: 'POST',
      body: JSON.stringify(parsed),
    });
    audio.sfx.playUnitReady();
    importModalOpen.value = false;
    importJsonText.value = '';
    await topicsStore.fetchHomeData();
    router.push(`/topics/${created.id}/edit`);
  } catch (err) {
    importError.value =
      err instanceof Error ? err.message : 'Invalid Unified Topic JSON or import failed';
  } finally {
    importingJson.value = false;
  }
}
</script>

<template>
  <div class="max-w-6xl mx-auto px-4 py-5 sm:py-8 space-y-6 sm:space-y-8">
    <!-- Missing Gemini Key Banner -->
    <div
      v-if="auth.canUseAi && settingsStore.settings && !settingsStore.settings.has_gemini_api_key"
      class="p-4 rounded-3xl bg-amber-50 border-2 border-amber-300 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
    >
      <div class="flex items-center gap-3 text-amber-900 font-bold text-sm">
        <AlertTriangle class="w-5 h-5 text-amber-600 shrink-0" />
        <span>
          {{
            auth.user?.is_admin
              ? 'Set your Gemini API key in Settings so Sprout can generate interactive courses!'
              : 'An admin needs to configure the Gemini API key in Settings before creating new topics.'
          }}
        </span>
      </div>
      <RouterLink
        v-if="auth.user?.is_admin"
        to="/settings"
        class="btn-3d btn-gold px-4 py-2 text-xs shrink-0"
      >
        Open Settings
      </RouterLink>
    </div>

    <!-- Hero Topic Generator (Educators with AI Enabled) -->
    <section
      v-if="auth.canCreateLessons && auth.canUseAi"
      class="card-chunky p-6 sm:p-8 bg-gradient-to-br from-white via-white to-[#ECFDF5]"
    >
      <div class="flex flex-col md:flex-row items-center gap-6">
        <SproutMascot mood="happy" :size="108" class="shrink-0" />
        <div class="flex-1 w-full space-y-4">
          <div>
            <h1 class="font-display text-2xl sm:text-4xl font-bold text-[#1E293B]">
              What do you want to learn today?
            </h1>
            <p class="text-sm sm:text-base text-gray-500 font-semibold mt-1">
              Type any skill, subject, or exam — Sprout builds an interactive quest path with memory hooks, exercises & explanations.
            </p>
          </div>

          <form @submit.prevent="openCreate()" class="flex flex-col sm:flex-row gap-2.5 sm:gap-3">
            <input
              ref="heroFileInputRef"
              type="file"
              multiple
              accept=".pdf,.txt,.md,.markdown,.csv,.tsv,.json,.yaml,.yml,.xml,.html,.htm,.css,.js,.mjs,.cjs,.ts,.tsx,.jsx,.py,.rs,.go,.java,.kt,.swift,.c,.h,.cpp,.hpp,.cs,.rb,.php,.sh,.bash,.zsh,.sql,.toml,.ini,.cfg,.tex,.org,.rst,.log,.png,.jpg,.jpeg,.webp"
              class="hidden"
              @change="onHeroFilesSelected"
            />
            <input
              v-model="heroPrompt"
              type="text"
              placeholder="e.g., Quantum Computing Basics, Python Drills, or upload notes..."
              class="flex-1 px-4 py-3.5 rounded-2xl border-2 border-[#E2E8F0] bg-white focus:border-[#10B981] outline-none font-bold text-base"
            />
            <button
              type="button"
              @click="audio.sfx.playClick(); heroFileInputRef?.click()"
              class="btn-3d btn-white px-4 py-3.5 text-sm shrink-0"
              title="Upload documents to ground this topic"
            >
              <Paperclip class="w-4 h-4 text-[#10B981]" />
              <span>{{ heroFiles.length > 0 ? `${heroFiles.length} File${heroFiles.length > 1 ? 's' : ''}` : 'Upload Files' }}</span>
            </button>
            <button type="submit" class="btn-3d btn-green px-6 py-3.5 text-sm shrink-0">
              <Sparkles class="w-4 h-4" />
              Build Quest
            </button>
          </form>

          <div class="flex flex-wrap items-center gap-2">
            <span class="text-xs font-extrabold uppercase tracking-wide text-gray-400">Try:</span>
            <button
              v-for="idea in starterIdeas"
              :key="idea"
              @click="openCreate(idea)"
              class="px-3 py-1 rounded-full bg-white border border-gray-200 hover:border-[#10B981] text-xs font-bold text-gray-600 cursor-pointer transition-colors"
            >
              {{ idea }}
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- Shared Learning Mode / Student Mode Banner -->
    <section
      v-else
      class="card-chunky p-6 sm:p-8 bg-gradient-to-br from-white via-white to-sky-50"
    >
      <div class="flex flex-col md:flex-row items-center gap-6">
        <SproutMascot :mood="auth.isStudent ? 'happy' : 'idle'" :size="104" class="shrink-0" />
        <div class="flex-1 w-full space-y-4">
          <div v-if="auth.isStudent" class="space-y-1.5">
            <div class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-sky-100 text-sky-800 text-xs font-extrabold uppercase tracking-wider">
              <Sparkles class="w-3.5 h-3.5" />
              Student Learning Mode
            </div>
            <h1 class="font-display text-2xl sm:text-3xl font-bold text-[#1E293B]">
              Learn from topics assigned or shared with you
            </h1>
            <p class="text-sm sm:text-base text-gray-600 font-semibold">
              {{
                auth.canUseAi
                  ? 'You can play assigned and shared lessons, join courses via share code, earn XP, review mistakes, and chat with Sprout AI.'
                  : 'You can play assigned and shared lessons, join courses via share code, earn XP, and review mistakes.'
              }}
            </p>
          </div>
          <div v-else class="space-y-1.5">
            <div class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-amber-100 text-amber-800 text-xs font-extrabold uppercase tracking-wider">
              <Lock class="w-3.5 h-3.5" />
              Shared Learning Mode · Pending Admin Approval
            </div>
            <h1 class="font-display text-2xl sm:text-3xl font-bold text-[#1E293B]">
              Learn from topics shared with you
            </h1>
            <p class="text-sm sm:text-base text-gray-600 font-semibold">
              You can accept invites, join courses via share code, play every level, earn XP, and review mistakes. Generating new topics and using Sprout AI chat are disabled until an admin approves your account.
            </p>
          </div>

          <form @submit.prevent="joinByCode" class="flex flex-col sm:flex-row gap-3">
            <div class="relative flex-1">
              <Link2 class="w-4 h-4 text-gray-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
              <input
                v-model="shareCodeInput"
                type="text"
                placeholder="Paste a share code or /share/... link to join a topic..."
                class="w-full pl-10 pr-4 py-3 rounded-2xl border-2 border-[#E2E8F0] bg-white focus:border-[#0EA5E9] outline-none font-bold text-sm"
              />
            </div>
            <button type="submit" class="btn-3d btn-blue px-6 py-3 text-sm shrink-0">
              Join Shared Topic
            </button>
            <RouterLink
              v-if="auth.canViewLibrary"
              to="/library"
              @click="audio.sfx.playClick()"
              class="btn-3d btn-green px-5 py-3 text-sm shrink-0"
            >
              <Compass class="w-4 h-4" />
              Browse Library
            </RouterLink>
          </form>
          <div v-if="auth.canCreateLessons" class="flex flex-wrap items-center gap-2 pt-1">
            <RouterLink
              to="/studio/new"
              @click="audio.sfx.playClick()"
              class="btn-3d btn-white px-4 py-2 text-xs"
            >
              <Pencil class="w-3.5 h-3.5 text-[#10B981]" />
              Create Manually in Studio
            </RouterLink>
            <button
              type="button"
              @click="importModalOpen = true; importError = ''; audio.sfx.playClick()"
              class="btn-3d btn-white px-4 py-2 text-xs"
            >
              <FileJson class="w-3.5 h-3.5 text-amber-600" />
              Import Topic JSON
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- Due Mistakes Banner -->
    <section
      v-if="topicsStore.dueMistakes.length > 0"
      class="p-5 rounded-3xl bg-rose-50 border-2 border-rose-200 flex flex-col sm:flex-row sm:items-center justify-between gap-4"
    >
      <div class="flex items-center gap-3">
        <div class="w-11 h-11 rounded-2xl bg-[#EF4444] text-white flex items-center justify-center shrink-0">
          <RotateCcw class="w-5 h-5" />
        </div>
        <div>
          <h3 class="font-display text-lg font-bold text-rose-900">
            {{ topicsStore.dueMistakes.length }} Mistake{{ topicsStore.dueMistakes.length > 1 ? 's' : '' }} Ready for Spaced Review
          </h3>
          <p class="text-xs font-bold text-rose-700">
            Quick recall boosts retention and restores +1 Heart per mastered answer!
          </p>
        </div>
      </div>
      <RouterLink to="/review" @click="audio.sfx.playClick()" class="btn-3d btn-red px-5 py-2.5 text-xs shrink-0">
        Review Mistakes
      </RouterLink>
    </section>

    <!-- Pending Direct Share Invites -->
    <section v-if="topicsStore.pendingInvites.length > 0" class="space-y-3">
      <h2 class="font-display text-xl font-bold flex items-center gap-2">
        <Users class="w-5 h-5 text-[#0EA5E9]" />
        Shared With You (Pending Invites)
      </h2>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div
          v-for="inv in topicsStore.pendingInvites"
          :key="inv.share_id"
          class="card-chunky p-4 flex flex-col sm:flex-row sm:items-center justify-between gap-3 sm:gap-4 bg-sky-50/40"
        >
          <div class="flex items-center gap-3 min-w-0">
            <span class="text-3xl shrink-0">{{ inv.icon_emoji }}</span>
            <div class="min-w-0">
              <div class="font-display font-bold text-base truncate">{{ inv.topic_title }}</div>
              <div class="text-xs font-bold text-gray-500">
                From @{{ inv.shared_by_username }} • {{ inv.difficulty }}
              </div>
            </div>
          </div>
          <button @click="acceptInvite(inv.share_id)" class="btn-3d btn-blue px-4 py-2 text-xs shrink-0 w-full sm:w-auto">
            Accept & Play
          </button>
        </div>
      </div>
    </section>

    <!-- My Topics (Educators only) -->
    <section v-if="auth.canCreateLessons" class="space-y-4">
      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <h2 class="font-display text-2xl font-bold text-[#1E293B]">
          My Learning Paths ({{ myTopics.length }})
        </h2>

        <div class="flex flex-wrap items-center gap-2">
          <form @submit.prevent="joinByCode" class="flex items-center gap-2 flex-1 sm:flex-initial min-w-0">
            <div class="relative flex-1 sm:flex-initial min-w-0">
              <Link2 class="w-4 h-4 text-gray-400 absolute left-3 top-1/2 -translate-y-1/2" />
              <input
                v-model="shareCodeInput"
                type="text"
                placeholder="Join share code..."
                class="pl-9 pr-3 py-2 rounded-2xl border-2 border-[#E2E8F0] bg-white text-xs font-bold outline-none focus:border-[#0EA5E9] w-full sm:w-40"
              />
            </div>
            <button type="submit" class="btn-3d btn-white px-3 py-2 text-xs shrink-0">Join</button>
          </form>
          <RouterLink
            v-if="auth.canCreateLessons"
            to="/studio/new"
            @click="audio.sfx.playClick()"
            class="btn-3d btn-white px-3.5 py-2 text-xs shrink-0"
          >
            <Pencil class="w-3.5 h-3.5 text-[#10B981]" />
            Create Manually
          </RouterLink>
          <button
            v-if="auth.canCreateLessons"
            type="button"
            @click="importModalOpen = true; importError = ''; audio.sfx.playClick()"
            class="btn-3d btn-white px-3.5 py-2 text-xs shrink-0"
          >
            <FileJson class="w-3.5 h-3.5 text-amber-600" />
            Import JSON
          </button>
          <button
            v-if="auth.canCreateLessons && auth.canUseAi"
            @click="openCreate('')"
            class="btn-3d btn-green px-4 py-2 text-xs shrink-0"
          >
            <Plus class="w-4 h-4" />
            AI Topic
          </button>
        </div>
      </div>

      <div v-if="topicsStore.loading && topicsStore.topics.length === 0" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
        <div v-for="n in 3" :key="n" class="card-chunky h-56 animate-pulse bg-gray-100" />
      </div>

      <div v-else-if="myTopics.length === 0" class="card-chunky p-10 text-center space-y-3">
        <div class="flex justify-center">
          <SproutMascot mood="idle" :size="80" />
        </div>
        <h3 class="font-display text-xl font-bold">No topics yet — plant your first seed!</h3>
        <p class="text-sm text-gray-500 font-semibold max-w-md mx-auto">
          Enter anything you're curious about above and Sprout will generate a custom interactive course.
        </p>
      </div>

      <div v-else class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
        <TopicCard
          v-for="t in myTopics"
          :key="t.id"
          :topic="t"
          @open="openTopic"
          @share="(topic) => { audio.sfx.playClick(); shareTarget = topic; }"
          @delete="handleDelete"
        />
      </div>
    </section>

    <!-- Assigned & Shared With Me -->
    <section v-if="sharedTopics.length > 0 || !auth.canCreateLessons || !auth.canUseAi" class="space-y-4">
      <h2 class="font-display text-2xl font-bold text-[#1E293B]">
        {{ auth.isStudent ? 'Assigned & Shared Lessons' : 'Shared With Me' }} ({{ sharedTopics.length }})
      </h2>

      <div
        v-if="topicsStore.loading && topicsStore.topics.length === 0"
        class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5"
      >
        <div v-for="n in 3" :key="n" class="card-chunky h-56 animate-pulse bg-gray-100" />
      </div>

      <div
        v-else-if="sharedTopics.length === 0"
        class="card-chunky p-10 text-center space-y-3"
      >
        <div class="flex justify-center">
          <SproutMascot mood="idle" :size="80" />
        </div>
        <h3 class="font-display text-xl font-bold">No shared topics yet</h3>
        <p class="text-sm text-gray-500 font-semibold max-w-md mx-auto">
          Ask a classmate or admin to share a topic with you directly, or paste a share code above to get started.
        </p>
      </div>

      <div v-else class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
        <TopicCard
          v-for="t in sharedTopics"
          :key="t.id"
          :topic="t"
          @open="openTopic"
          @share="() => {}"
          @delete="handleDelete"
        />
      </div>
    </section>

    <CreateTopicModal
      v-if="auth.canCreateLessons && auth.canUseAi"
      :open="createModalOpen"
      :initial-prompt="createInitialPrompt"
      :initial-files="createInitialFiles"
      @close="createModalOpen = false"
      @created="onTopicCreated"
    />

    <ShareTopicModal
      :open="Boolean(shareTarget)"
      :topic-id="shareTarget?.id || ''"
      :topic-title="shareTarget?.title || ''"
      :is-public="shareTarget?.is_public"
      @close="shareTarget = null"
    />

    <!-- Import Unified Topic JSON Modal -->
    <div
      v-if="importModalOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4"
      @click.self="importModalOpen = false"
    >
      <div class="card-chunky w-full max-w-xl p-5 sm:p-6 space-y-4 bg-white">
        <div class="flex items-start justify-between gap-3">
          <div>
            <h3 class="font-display text-xl font-bold text-[#1E293B]">📥 Import Unified Topic JSON</h3>
            <p class="text-xs font-bold text-gray-500">
              Creates a course usable in both Quest Path & 3D Archipelago and opens it in Studio.
            </p>
          </div>
          <button @click="importModalOpen = false" class="p-1.5 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer">
            <X class="w-5 h-5" />
          </button>
        </div>

        <div v-if="importError" class="p-3 rounded-xl bg-rose-50 border border-rose-200 text-xs font-bold text-rose-700">
          {{ importError }}
        </div>

        <div class="flex justify-end">
          <label class="btn-3d btn-white px-3 py-1.5 text-xs cursor-pointer">
            <Upload class="w-3.5 h-3.5" />
            Choose .json File
            <input type="file" accept=".json,application/json" @change="onImportFileChange" class="hidden" />
          </label>
        </div>

        <textarea
          v-model="importJsonText"
          rows="9"
          spellcheck="false"
          placeholder='{ "schema_version": 2, "title": "...", "biome": "meadow", "units": [...] }'
          class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-mono text-xs bg-slate-50"
        />

        <div class="flex justify-end gap-2">
          <button @click="importModalOpen = false" class="btn-3d btn-white px-4 py-2 text-xs">
            Cancel
          </button>
          <button
            @click="submitImportJson"
            :disabled="!importJsonText.trim() || importingJson"
            class="btn-3d btn-green px-5 py-2 text-xs"
          >
            {{ importingJson ? 'Importing...' : 'Import Course' }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
