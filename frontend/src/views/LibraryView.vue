<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import {
  Compass,
  Search,
  Hash,
  Users,
  Plus,
  Check,
  Play,
  BookOpen,
  FileText,
  X,
} from 'lucide-vue-next';
import SproutMascot from '../components/SproutMascot.vue';
import { useTopicsStore } from '../stores/topics';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type { PublicTopic, TagSummary } from '../types';

const router = useRouter();
const topicsStore = useTopicsStore();
const auth = useAuthStore();
const audio = useAudioStore();

const topics = ref<PublicTopic[]>([]);
const availableTags = ref<TagSummary[]>([]);
const loading = ref(true);
const searchQuery = ref('');
const selectedTag = ref('');
const selectedDifficulty = ref<'all' | 'beginner' | 'intermediate' | 'advanced'>('all');
const selectedScope = ref<'all' | 'account' | 'public'>('all');
const enrollingId = ref<string | null>(null);
const errorMsg = ref('');

const canSeePublicScope = computed(
  () => !auth.isStudent || auth.user?.student_library_access === 'account_and_public',
);

let searchTimer: number | null = null;

async function loadLibrary() {
  loading.value = true;
  errorMsg.value = '';
  try {
    const res = await topicsStore.fetchPublicLibrary({
      q: searchQuery.value,
      tag: selectedTag.value,
      difficulty: selectedDifficulty.value,
      scope: canSeePublicScope.value ? selectedScope.value : 'account',
    });
    topics.value = res.topics;
    availableTags.value = res.available_tags;
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to load public library';
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  loadLibrary();
});

function onSearchInput() {
  if (searchTimer) clearTimeout(searchTimer);
  searchTimer = window.setTimeout(loadLibrary, 250);
}

function selectTag(tag: string) {
  audio.sfx.playSelect();
  selectedTag.value = selectedTag.value === tag ? '' : tag;
  loadLibrary();
}

function selectDifficulty(diff: 'all' | 'beginner' | 'intermediate' | 'advanced') {
  audio.sfx.playSelect();
  selectedDifficulty.value = diff;
  loadLibrary();
}

function selectScope(scope: 'all' | 'account' | 'public') {
  audio.sfx.playSelect();
  selectedScope.value = scope;
  loadLibrary();
}

function clearFilters() {
  audio.sfx.playClick();
  searchQuery.value = '';
  selectedTag.value = '';
  selectedDifficulty.value = 'all';
  selectedScope.value = 'all';
  loadLibrary();
}

async function addTopic(topic: PublicTopic) {
  if (enrollingId.value) return;
  enrollingId.value = topic.id;
  try {
    await topicsStore.enrollFromLibrary(topic.id);
    topic.already_enrolled = true;
    topic.learners_count += 1;
    audio.sfx.playCorrect(1);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to add topic';
  } finally {
    enrollingId.value = null;
  }
}

function openTopic(topicId: string) {
  audio.sfx.playClick();
  router.push(`/topics/${topicId}`);
}
</script>

<template>
  <div class="max-w-6xl mx-auto px-4 py-5 sm:py-8 space-y-6">
    <!-- Header -->
    <section class="card-chunky p-6 sm:p-8 bg-gradient-to-br from-white via-white to-sky-50">
      <div class="flex flex-col md:flex-row md:items-center justify-between gap-5">
        <div class="flex items-center gap-4">
          <div class="w-14 h-14 rounded-2xl bg-[#10B981] border-b-4 border-[#059669] text-white flex items-center justify-center shrink-0">
            <Compass class="w-7 h-7" />
          </div>
          <div>
            <h1 class="font-display text-2xl sm:text-3xl font-bold text-[#1E293B]">
              Learning Library
            </h1>
            <p class="text-sm sm:text-base text-gray-600 font-semibold mt-0.5">
              Discover courses from your account and the public community, filter by tag, and add them to your dashboard.
            </p>
          </div>
        </div>

        <RouterLink
          to="/"
          @click="audio.sfx.playClick()"
          class="btn-3d btn-white px-4 py-2.5 text-xs shrink-0 self-start md:self-auto"
        >
          Back to My Topics
        </RouterLink>
      </div>

      <!-- Scope Tabs -->
      <div v-if="canSeePublicScope" class="mt-5 flex flex-wrap gap-2">
        <button
          @click="selectScope('all')"
          class="px-3.5 py-2 rounded-xl border-2 text-xs font-extrabold cursor-pointer"
          :class="selectedScope === 'all' ? 'border-[#10B981] bg-emerald-50 text-[#059669]' : 'border-[#E2E8F0] bg-white text-gray-600'"
        >
          All Available
        </button>
        <button
          @click="selectScope('account')"
          class="px-3.5 py-2 rounded-xl border-2 text-xs font-extrabold cursor-pointer"
          :class="selectedScope === 'account' ? 'border-[#0EA5E9] bg-sky-50 text-[#0284C7]' : 'border-[#E2E8F0] bg-white text-gray-600'"
        >
          My Account Only
        </button>
        <button
          @click="selectScope('public')"
          class="px-3.5 py-2 rounded-xl border-2 text-xs font-extrabold cursor-pointer"
          :class="selectedScope === 'public' ? 'border-[#10B981] bg-emerald-50 text-[#059669]' : 'border-[#E2E8F0] bg-white text-gray-600'"
        >
          Public Library
        </button>
      </div>

      <!-- Search & Difficulty Filters -->
      <div class="mt-6 flex flex-col sm:flex-row gap-3">
        <div class="relative flex-1">
          <Search class="w-4 h-4 text-gray-400 absolute left-3.5 top-1/2 -translate-y-1/2" />
          <input
            v-model="searchQuery"
            @input="onSearchInput"
            type="text"
            placeholder="Search courses by title, description, or tag..."
            class="w-full pl-10 pr-4 py-3 rounded-2xl border-2 border-[#E2E8F0] bg-white focus:border-[#10B981] outline-none font-bold text-sm"
          />
        </div>

        <div class="flex flex-wrap gap-1.5">
          <button
            v-for="diff in (['all', 'beginner', 'intermediate', 'advanced'] as const)"
            :key="diff"
            @click="selectDifficulty(diff)"
            class="px-3.5 py-2.5 rounded-2xl border-2 text-xs font-extrabold capitalize cursor-pointer transition-colors"
            :class="
              selectedDifficulty === diff
                ? 'border-[#10B981] bg-emerald-50 text-[#059669]'
                : 'border-[#E2E8F0] bg-white text-gray-600 hover:bg-gray-50'
            "
          >
            {{ diff }}
          </button>
        </div>
      </div>

      <!-- Tag Filter Pills -->
      <div v-if="availableTags.length > 0" class="mt-4 flex flex-wrap items-center gap-2">
        <span class="text-xs font-extrabold uppercase tracking-wide text-gray-400 mr-1">
          Tags:
        </span>
        <button
          v-for="t in availableTags"
          :key="t.name"
          @click="selectTag(t.name)"
          class="inline-flex items-center gap-1 px-3 py-1 rounded-full border text-xs font-extrabold cursor-pointer transition-colors"
          :class="
            selectedTag === t.name
              ? 'bg-[#10B981] border-[#059669] text-white'
              : 'bg-white border-gray-200 text-gray-600 hover:border-[#10B981]'
          "
        >
          <Hash class="w-3 h-3" />
          <span>{{ t.name }}</span>
          <span
            class="text-[10px] px-1.5 py-0.2 rounded-full"
            :class="selectedTag === t.name ? 'bg-white/20 text-white' : 'bg-gray-100 text-gray-500'"
          >
            {{ t.topic_count }}
          </span>
        </button>

        <button
          v-if="searchQuery || selectedTag || selectedDifficulty !== 'all'"
          @click="clearFilters"
          class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full text-xs font-extrabold text-rose-600 hover:bg-rose-50 cursor-pointer"
        >
          <X class="w-3.5 h-3.5" />
          Clear
        </button>
      </div>
    </section>

    <div
      v-if="errorMsg"
      class="p-4 rounded-2xl bg-rose-50 border-2 border-rose-200 text-rose-700 text-sm font-bold"
    >
      {{ errorMsg }}
    </div>

    <!-- Loading Skeleton -->
    <div v-if="loading" class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
      <div v-for="n in 6" :key="n" class="card-chunky h-60 animate-pulse bg-gray-100" />
    </div>

    <!-- Empty State -->
    <div v-else-if="topics.length === 0" class="card-chunky p-10 text-center space-y-3">
      <div class="flex justify-center">
        <SproutMascot mood="idle" :size="88" />
      </div>
      <h3 class="font-display text-xl font-bold text-[#1E293B]">
        No published topics match your filters
      </h3>
      <p class="text-sm text-gray-500 font-semibold max-w-md mx-auto">
        Try clearing your search or tag filter, or publish one of your own generated courses!
      </p>
    </div>

    <!-- Library Grid -->
    <div v-else class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5">
      <div
        v-for="topic in topics"
        :key="topic.id"
        class="card-chunky p-5 flex flex-col justify-between gap-4 hover:border-[#10B981] transition-colors"
      >
        <div class="space-y-3">
          <div class="flex items-start gap-3">
            <div
              class="w-12 h-12 rounded-2xl flex items-center justify-center text-2xl shrink-0 border-2 border-black/5"
              :style="{ backgroundColor: topic.accent_color + '20' }"
            >
              {{ topic.icon_emoji }}
            </div>
            <div class="min-w-0">
              <h3 class="font-display text-lg font-bold leading-snug text-[#1E293B]">
                {{ topic.title }}
              </h3>
              <div class="flex items-center gap-1.5 mt-0.5 text-xs font-bold text-gray-500 flex-wrap">
                <span>by @{{ topic.creator_username }}</span>
                <span>•</span>
                <span class="capitalize">{{ topic.difficulty }}</span>
              </div>
            </div>
          </div>

          <p class="text-sm text-gray-600 font-semibold line-clamp-2">
            {{ topic.description }}
          </p>

          <!-- Tags -->
          <div v-if="topic.tags.length > 0" class="flex flex-wrap gap-1.5">
            <button
              v-for="tag in topic.tags"
              :key="tag"
              @click="selectTag(tag)"
              class="inline-flex items-center gap-0.5 px-2.5 py-0.5 rounded-full text-[11px] font-extrabold cursor-pointer transition-colors"
              :class="
                selectedTag === tag
                  ? 'bg-[#10B981] text-white'
                  : 'bg-slate-100 text-slate-700 hover:bg-emerald-100 hover:text-emerald-800'
              "
            >
              <Hash class="w-3 h-3 opacity-60" />
              {{ tag }}
            </button>
          </div>
        </div>

        <div class="space-y-3 pt-1">
          <div class="flex items-center justify-between text-xs font-extrabold text-gray-500">
            <span class="inline-flex items-center gap-1">
              <BookOpen class="w-3.5 h-3.5 text-[#10B981]" />
              {{ topic.total_units }} units • {{ topic.total_levels }} levels
            </span>
            <span class="inline-flex items-center gap-1 text-sky-600">
              <Users class="w-3.5 h-3.5" />
              {{ topic.learners_count }} learner{{ topic.learners_count === 1 ? '' : 's' }}
            </span>
          </div>

          <div v-if="topic.document_count > 0" class="flex items-center gap-1 text-[11px] font-extrabold text-emerald-700">
            <FileText class="w-3.5 h-3.5" />
            Grounded in {{ topic.document_count }} source document{{ topic.document_count > 1 ? 's' : '' }}
          </div>

          <div v-if="topic.already_enrolled" class="flex gap-2">
            <span class="flex-1 inline-flex items-center justify-center gap-1.5 py-2.5 px-3 rounded-2xl bg-emerald-50 border-2 border-emerald-200 text-emerald-700 text-xs font-extrabold">
              <Check class="w-4 h-4" />
              In Your Account
            </span>
            <button
              @click="openTopic(topic.id)"
              class="btn-3d btn-green px-4 py-2.5 text-xs shrink-0"
            >
              <Play class="w-3.5 h-3.5 fill-current" />
              Open
            </button>
          </div>

          <button
            v-else
            :disabled="enrollingId === topic.id"
            @click="addTopic(topic)"
            class="btn-3d btn-blue w-full py-2.5 text-xs"
          >
            <Plus class="w-4 h-4" />
            {{ enrollingId === topic.id ? 'Adding...' : 'Add to My Account' }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
