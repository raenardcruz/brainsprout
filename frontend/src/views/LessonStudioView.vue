<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import {
  ArrowDown,
  ArrowLeft,
  ArrowUp,
  BookOpen,
  Download,
  Eye,
  FileJson,
  Layers,
  Map as MapIcon,
  Mountain,
  Plus,
  Save,
  Settings2,
  Sparkles,
  Trash2,
  Upload,
} from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import JsonInspectorModal from '../components/JsonInspectorModal.vue';
import ConceptCardView from '../components/exercises/ConceptCard.vue';
import FillBlankEx from '../components/exercises/FillBlankEx.vue';
import GuidedActivityEx from '../components/exercises/GuidedActivityEx.vue';
import MatchPairsEx from '../components/exercises/MatchPairsEx.vue';
import MultipleChoiceEx from '../components/exercises/MultipleChoiceEx.vue';
import OrderSequenceEx from '../components/exercises/OrderSequenceEx.vue';
import TrueFalseSpotEx from '../components/exercises/TrueFalseSpotEx.vue';
import ConceptCardEditor from '../components/studio/ConceptCardEditor.vue';
import ExerciseListEditor from '../components/studio/ExerciseListEditor.vue';
import { useAudioStore } from '../stores/audio';
import { useAuthStore } from '../stores/auth';
import { KNOWN_BUILDING_TYPES } from '../three/modelLibrary';
import type {
  BiomeType,
  ConceptCard,
  Exercise,
  LevelContentJson,
  LevelDto,
  PortableTopicJson,
  TopicDetail,
  UnitDto,
} from '../types';

const route = useRoute();
const router = useRouter();
const audio = useAudioStore();
const auth = useAuthStore();

const isNewMode = computed(() => route.name === 'studio-new' || !route.params.id);
const topicId = computed(() => (typeof route.params.id === 'string' ? route.params.id : ''));

// --- New Topic / Import Mode State ---
const createTab = ref<'manual' | 'import'>('manual');
const newForm = ref({
  title: '',
  description: '',
  difficulty: 'beginner',
  icon_emoji: '🌱',
  accent_color: '#10B981',
  biome: 'meadow' as BiomeType,
  learning_goal: '',
  tagsCsv: '',
});
const importJsonText = ref('');
const creating = ref(false);
const createError = ref('');

// --- Edit Topic State ---
const topic = ref<TopicDetail | null>(null);
const loading = ref(false);
const loadError = ref('');

type Selection =
  | { kind: 'topic' }
  | { kind: 'unit'; unitId: string }
  | { kind: 'level'; unitId: string; levelId: string };

const selection = ref<Selection>({ kind: 'topic' });
const levelTab = ref<'cards' | 'exercises' | 'preview'>('cards');
const saving = ref(false);
const statusBanner = ref<{ kind: 'success' | 'error'; text: string } | null>(null);

// Topic Draft
const topicDraft = ref({
  title: '',
  description: '',
  difficulty: 'beginner',
  icon_emoji: '🌱',
  accent_color: '#10B981',
  biome: 'meadow' as BiomeType,
  learning_goal: '',
  tagsCsv: '',
});

// Unit Draft
const unitDraft = ref({
  title: '',
  description: '',
  color_theme: 'green',
  building_type: 'hut',
  objectivesText: '',
});

// Level Draft
const levelDraft = ref<{
  title: string;
  subtitle: string;
  level_type: 'lesson' | 'practice' | 'boss_review';
  difficulty: 'easy' | 'medium' | 'hard';
  xp_reward: number;
  concept_cards: ConceptCard[];
  exercises: Exercise[];
}>({
  title: '',
  subtitle: '',
  level_type: 'lesson',
  difficulty: 'easy',
  xp_reward: 20,
  concept_cards: [],
  exercises: [],
});

// Export / Inspect v2 JSON Modal
const jsonModalData = ref<PortableTopicJson | null>(null);
const showJsonModal = ref(false);

// Live Preview local interactive state
const previewMcSelected = ref<Record<string, number | null>>({});
const previewTfSelected = ref<Record<string, boolean | null>>({});

const BIOME_OPTIONS: { value: BiomeType; label: string; emoji: string }[] = [
  { value: 'meadow', label: 'Meadow Isle', emoji: '🌿' },
  { value: 'autumn', label: 'Autumn Cove', emoji: '🍂' },
  { value: 'tropical', label: 'Tropical Lagoon', emoji: '🌴' },
  { value: 'alpine', label: 'Alpine Peak', emoji: '🏔️' },
];

const BUILDING_OPTIONS = Array.from(KNOWN_BUILDING_TYPES)
  .filter((b) => !b.startsWith('upgrade_'))
  .sort();

const THEME_COLORS = ['green', 'blue', 'amber', 'purple', 'rose', 'teal'];

const EMOJI_PRESETS = ['🌱', '💻', '🧠', '📖', '📐', '🧪', '🎨', '🌍', '🏛️', '🎵'];

const currentUnit = computed<UnitDto | null>(() => {
  if (!topic.value) return null;
  if (selection.value.kind === 'unit' || selection.value.kind === 'level') {
    const uid = selection.value.unitId;
    return topic.value.units.find((u) => u.id === uid) ?? null;
  }
  return null;
});

const currentLevel = computed<LevelDto | null>(() => {
  if (!currentUnit.value || selection.value.kind !== 'level') return null;
  const lid = selection.value.levelId;
  return currentUnit.value.levels.find((l) => l.id === lid) ?? null;
});

const canEdit = computed(() => {
  if (!topic.value) return false;
  return topic.value.role === 'owner' || Boolean(auth.user?.is_admin);
});

function setBanner(kind: 'success' | 'error', text: string) {
  statusBanner.value = { kind, text };
  if (kind === 'success') {
    window.setTimeout(() => {
      if (statusBanner.value?.text === text) statusBanner.value = null;
    }, 3500);
  }
}

function hydrateTopicDraft(t: TopicDetail) {
  topicDraft.value = {
    title: t.title,
    description: t.description,
    difficulty: t.difficulty,
    icon_emoji: t.icon_emoji || '🌱',
    accent_color: t.accent_color || '#10B981',
    biome: t.biome || 'meadow',
    learning_goal: t.learning_goal || '',
    tagsCsv: (t.tags ?? []).join(', '),
  };
}

function hydrateUnitDraft(u: UnitDto) {
  unitDraft.value = {
    title: u.title,
    description: u.description,
    color_theme: u.color_theme || 'green',
    building_type: u.building_type || 'hut',
    objectivesText: (u.learning_objectives ?? []).join('\n'),
  };
}

function hydrateLevelDraft(l: LevelDto) {
  const content: LevelContentJson = l.content_json
    ? (JSON.parse(JSON.stringify(l.content_json)) as LevelContentJson)
    : { concept_cards: [], exercises: [] };

  levelDraft.value = {
    title: l.title,
    subtitle: l.subtitle || '',
    level_type: l.level_type || 'lesson',
    difficulty: l.difficulty || 'easy',
    xp_reward: l.xp_reward || 20,
    concept_cards: (content.concept_cards ?? []).map((c) => ({
      ...c,
      blocks: c.blocks ?? [],
    })),
    exercises: content.exercises ?? [],
  };
}

async function fetchTopic(keepSelection = true) {
  if (isNewMode.value || !topicId.value) return;
  loading.value = true;
  loadError.value = '';
  try {
    const detail = await apiRequest<TopicDetail>(`/topics/${topicId.value}`);
    topic.value = detail;
    hydrateTopicDraft(detail);

    if (!keepSelection || selection.value.kind === 'topic') {
      if (!keepSelection && detail.units.length > 0 && detail.units[0].levels.length > 0) {
        const firstUnit = detail.units[0];
        const firstLevel = firstUnit.levels[0];
        selection.value = { kind: 'level', unitId: firstUnit.id, levelId: firstLevel.id };
        hydrateUnitDraft(firstUnit);
        hydrateLevelDraft(firstLevel);
      } else {
        selection.value = { kind: 'topic' };
      }
    } else if (selection.value.kind === 'unit') {
      const uid = selection.value.unitId;
      const found = detail.units.find((u) => u.id === uid);
      if (found) hydrateUnitDraft(found);
      else selection.value = { kind: 'topic' };
    } else if (selection.value.kind === 'level') {
      const uid = selection.value.unitId;
      const lid = selection.value.levelId;
      const foundUnit = detail.units.find((u) => u.id === uid);
      const foundLevel = foundUnit?.levels.find((l) => l.id === lid);
      if (foundUnit && foundLevel) {
        hydrateUnitDraft(foundUnit);
        hydrateLevelDraft(foundLevel);
      } else if (foundUnit) {
        selection.value = { kind: 'unit', unitId: foundUnit.id };
        hydrateUnitDraft(foundUnit);
      } else {
        selection.value = { kind: 'topic' };
      }
    }
  } catch (err) {
    loadError.value = err instanceof Error ? err.message : 'Could not load topic for editing';
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  if (!isNewMode.value) {
    void fetchTopic(false);
  }
});

watch(
  () => route.params.id,
  () => {
    if (!isNewMode.value) {
      void fetchTopic(false);
    } else {
      topic.value = null;
    }
  },
);

// --- New Topic / Import JSON Actions ---
async function submitCreateManual() {
  if (!newForm.value.title.trim() || creating.value) return;
  creating.value = true;
  createError.value = '';
  try {
    const tags = newForm.value.tagsCsv
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    const created = await apiRequest<{ id: string }>('/topics/manual', {
      method: 'POST',
      body: JSON.stringify({
        title: newForm.value.title.trim(),
        description: newForm.value.description.trim(),
        difficulty: newForm.value.difficulty,
        icon_emoji: newForm.value.icon_emoji.trim() || '🌱',
        accent_color: newForm.value.accent_color,
        biome: newForm.value.biome,
        learning_goal: newForm.value.learning_goal.trim(),
        tags,
      }),
    });
    audio.sfx.playUnitReady();
    router.replace(`/topics/${created.id}/edit`);
  } catch (err) {
    createError.value = err instanceof Error ? err.message : 'Failed to create topic';
  } finally {
    creating.value = false;
  }
}

async function handleJsonFilePick(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  importJsonText.value = await file.text();
  input.value = '';
}

async function submitImportJson() {
  if (!importJsonText.value.trim() || creating.value) return;
  creating.value = true;
  createError.value = '';
  try {
    const parsed = JSON.parse(importJsonText.value);
    const created = await apiRequest<{ id: string }>('/topics/import-json', {
      method: 'POST',
      body: JSON.stringify(parsed),
    });
    audio.sfx.playUnitReady();
    router.replace(`/topics/${created.id}/edit`);
  } catch (err) {
    createError.value =
      err instanceof Error ? err.message : 'Invalid Unified Topic JSON or import failed';
  } finally {
    creating.value = false;
  }
}

// --- Tree Navigation ---
function selectTopicSettings() {
  audio.sfx.playClick();
  if (topic.value) hydrateTopicDraft(topic.value);
  selection.value = { kind: 'topic' };
}

function selectUnit(u: UnitDto) {
  audio.sfx.playClick();
  hydrateUnitDraft(u);
  selection.value = { kind: 'unit', unitId: u.id };
}

function selectLevel(u: UnitDto, l: LevelDto) {
  audio.sfx.playClick();
  hydrateUnitDraft(u);
  hydrateLevelDraft(l);
  selection.value = { kind: 'level', unitId: u.id, levelId: l.id };
}

// --- Save Topic / Unit / Level ---
async function saveTopicMetadata() {
  if (!topic.value || saving.value) return;
  saving.value = true;
  try {
    const tags = topicDraft.value.tagsCsv
      .split(',')
      .map((s) => s.trim())
      .filter(Boolean);
    await apiRequest(`/topics/${topic.value.id}`, {
      method: 'PATCH',
      body: JSON.stringify({
        title: topicDraft.value.title.trim(),
        description: topicDraft.value.description.trim(),
        difficulty: topicDraft.value.difficulty,
        icon_emoji: topicDraft.value.icon_emoji.trim() || '🌱',
        accent_color: topicDraft.value.accent_color,
        biome: topicDraft.value.biome,
        learning_goal: topicDraft.value.learning_goal.trim(),
        tags,
      }),
    });
    audio.sfx.playUnitReady();
    await fetchTopic(true);
    setBanner('success', 'Topic settings saved!');
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Failed to save topic settings');
  } finally {
    saving.value = false;
  }
}

async function saveUnit() {
  if (!topic.value || !currentUnit.value || saving.value) return;
  saving.value = true;
  try {
    const learning_objectives = unitDraft.value.objectivesText
      .split('\n')
      .map((s) => s.trim())
      .filter(Boolean);
    await apiRequest(`/topics/${topic.value.id}/units/${currentUnit.value.id}`, {
      method: 'PATCH',
      body: JSON.stringify({
        title: unitDraft.value.title.trim(),
        description: unitDraft.value.description.trim(),
        color_theme: unitDraft.value.color_theme,
        building_type: unitDraft.value.building_type,
        learning_objectives,
      }),
    });
    audio.sfx.playUnitReady();
    await fetchTopic(true);
    setBanner('success', 'Unit & 3D building saved!');
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Failed to save unit');
  } finally {
    saving.value = false;
  }
}

async function saveLevel() {
  if (!topic.value || !currentLevel.value || saving.value) return;
  saving.value = true;
  try {
    await apiRequest(`/topics/${topic.value.id}/levels/${currentLevel.value.id}`, {
      method: 'PUT',
      body: JSON.stringify({
        title: levelDraft.value.title.trim(),
        subtitle: levelDraft.value.subtitle.trim(),
        level_type: levelDraft.value.level_type,
        difficulty: levelDraft.value.difficulty,
        xp_reward: Number(levelDraft.value.xp_reward) || 20,
        content_json: {
          concept_cards: levelDraft.value.concept_cards,
          exercises: levelDraft.value.exercises,
        },
      }),
    });
    audio.sfx.playUnitReady();
    await fetchTopic(true);
    setBanner('success', 'Level content & exercises saved!');
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Failed to save level');
  } finally {
    saving.value = false;
  }
}

// --- Add / Reorder / Delete Units & Levels ---
async function addUnit() {
  if (!topic.value || saving.value) return;
  saving.value = true;
  try {
    const nextNum = topic.value.units.length + 1;
    const created = await apiRequest<{ id: string }>(`/topics/${topic.value.id}/units`, {
      method: 'POST',
      body: JSON.stringify({
        title: `Unit ${nextNum}`,
        description: 'Describe what learners build and practice in this unit.',
        color_theme: THEME_COLORS[(nextNum - 1) % THEME_COLORS.length],
        building_type: 'hut',
        learning_objectives: ['Master core concepts'],
      }),
    });
    audio.sfx.playClick();
    await fetchTopic(true);
    const u = topic.value?.units.find((x) => x.id === created.id);
    if (u) selectUnit(u);
    setBanner('success', 'Added new unit!');
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not add unit');
  } finally {
    saving.value = false;
  }
}

async function moveUnit(unitIndex: number, dir: -1 | 1) {
  if (!topic.value) return;
  const target = unitIndex + dir;
  if (target < 0 || target >= topic.value.units.length) return;
  const ids = topic.value.units.map((u) => u.id);
  [ids[unitIndex], ids[target]] = [ids[target], ids[unitIndex]];
  try {
    await apiRequest(`/topics/${topic.value.id}/units/reorder`, {
      method: 'POST',
      body: JSON.stringify({ ids }),
    });
    audio.sfx.playClick();
    await fetchTopic(true);
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not reorder units');
  }
}

async function removeUnit(unitId: string) {
  if (!topic.value) return;
  if (!window.confirm('Delete this unit and all of its levels?')) return;
  try {
    await apiRequest(`/topics/${topic.value.id}/units/${unitId}`, { method: 'DELETE' });
    audio.sfx.playClick();
    if (selection.value.kind !== 'topic' && selection.value.unitId === unitId) {
      selection.value = { kind: 'topic' };
    }
    await fetchTopic(true);
    setBanner('success', 'Unit deleted.');
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not delete unit');
  }
}

async function addLevel(unit: UnitDto) {
  if (!topic.value || saving.value) return;
  saving.value = true;
  try {
    const nextNum = unit.levels.length + 1;
    const created = await apiRequest<{ id: string }>(
      `/topics/${topic.value.id}/units/${unit.id}/levels`,
      {
        method: 'POST',
        body: JSON.stringify({
          title: `Lesson ${nextNum}`,
          subtitle: 'Interactive concept card + quiz',
          level_type: 'lesson',
          difficulty: 'easy',
          xp_reward: 20,
        }),
      },
    );
    audio.sfx.playClick();
    await fetchTopic(true);
    const updatedUnit = topic.value?.units.find((u) => u.id === unit.id);
    const createdLevel = updatedUnit?.levels.find((l) => l.id === created.id);
    if (updatedUnit && createdLevel) {
      selectLevel(updatedUnit, createdLevel);
    }
    setBanner('success', 'Added new level!');
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not add level');
  } finally {
    saving.value = false;
  }
}

async function moveLevel(unit: UnitDto, levelIndex: number, dir: -1 | 1) {
  if (!topic.value) return;
  const target = levelIndex + dir;
  if (target < 0 || target >= unit.levels.length) return;
  const ids = unit.levels.map((l) => l.id);
  [ids[levelIndex], ids[target]] = [ids[target], ids[levelIndex]];
  try {
    await apiRequest(`/topics/${topic.value.id}/units/${unit.id}/levels/reorder`, {
      method: 'POST',
      body: JSON.stringify({ ids }),
    });
    audio.sfx.playClick();
    await fetchTopic(true);
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not reorder levels');
  }
}

async function removeLevel(levelId: string) {
  if (!topic.value) return;
  if (!window.confirm('Delete this level?')) return;
  try {
    await apiRequest(`/topics/${topic.value.id}/levels/${levelId}`, { method: 'DELETE' });
    audio.sfx.playClick();
    await fetchTopic(true);
    setBanner('success', 'Level deleted.');
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not delete level');
  }
}

async function togglePublish() {
  if (!topic.value) return;
  try {
    const res = await apiRequest<{ is_public: boolean }>(`/topics/${topic.value.id}/publish`, {
      method: 'POST',
    });
    topic.value.is_public = res.is_public;
    audio.sfx.playClick();
    setBanner(
      'success',
      res.is_public ? 'Published to Public Library!' : 'Removed from Public Library.',
    );
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not update publish status');
  }
}

async function inspectPortableJson() {
  if (!topic.value) return;
  try {
    jsonModalData.value = await apiRequest<PortableTopicJson>(`/topics/${topic.value.id}/json`);
    showJsonModal.value = true;
    audio.sfx.playClick();
  } catch (err) {
    setBanner('error', err instanceof Error ? err.message : 'Could not export topic JSON');
  }
}

function downloadPortableJson() {
  if (!jsonModalData.value) return;
  const blob = new Blob([JSON.stringify(jsonModalData.value, null, 2)], {
    type: 'application/json',
  });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `${(topic.value?.title || 'topic').toLowerCase().replace(/[^a-z0-9]+/g, '-')}-v2.json`;
  a.click();
  URL.revokeObjectURL(url);
}
</script>

<template>
  <div class="max-w-7xl mx-auto px-4 sm:px-6 py-6 sm:py-8">
    <!-- NEW TOPIC / IMPORT JSON MODE -->
    <div v-if="isNewMode" class="max-w-2xl mx-auto space-y-5">
      <div class="flex items-center justify-between gap-3">
        <RouterLink to="/" class="btn-3d btn-white px-3.5 py-2 text-xs">
          <ArrowLeft class="w-4 h-4" />
          Back to Home
        </RouterLink>
        <span class="px-3 py-1 rounded-full bg-emerald-50 border-2 border-emerald-200 text-xs font-extrabold text-[#059669]">
          ✨ Works in Both Quest Path & 3D Island
        </span>
      </div>

      <div class="card-chunky p-6 sm:p-7 space-y-5">
        <div>
          <h1 class="font-display text-2xl sm:text-3xl font-bold text-[#1E293B]">
            ✏️ Visual Lesson Studio
          </h1>
          <p class="text-sm font-semibold text-gray-500 mt-1">
            Build a custom interactive course from scratch with rich code, image, audio, video blocks & quizzes — or import a Unified JSON file.
          </p>
        </div>

        <div class="flex gap-2 border-b-2 border-[#E2E8F0]">
          <button
            @click="createTab = 'manual'"
            class="px-4 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer"
            :class="
              createTab === 'manual'
                ? 'bg-emerald-50 border-[#E2E8F0] text-[#059669]'
                : 'bg-transparent border-transparent text-gray-500'
            "
          >
            <Plus class="w-3.5 h-3.5 inline mr-1" />
            Create Blank Topic
          </button>
          <button
            @click="createTab = 'import'"
            class="px-4 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer"
            :class="
              createTab === 'import'
                ? 'bg-emerald-50 border-[#E2E8F0] text-[#059669]'
                : 'bg-transparent border-transparent text-gray-500'
            "
          >
            <FileJson class="w-3.5 h-3.5 inline mr-1" />
            Import Unified JSON
          </button>
        </div>

        <div v-if="createError" class="p-3 rounded-xl bg-rose-50 border-2 border-rose-200 text-xs font-bold text-rose-700">
          {{ createError }}
        </div>

        <!-- Manual Topic Form -->
        <form v-if="createTab === 'manual'" @submit.prevent="submitCreateManual" class="space-y-4">
          <div>
            <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
              Topic Title *
            </label>
            <input
              v-model="newForm.title"
              type="text"
              required
              placeholder="e.g. Spanish Travel Essentials, Rust Ownership, Jazz Chords..."
              class="w-full px-3.5 py-2.5 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-bold"
            />
          </div>

          <div>
            <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
              Description
            </label>
            <textarea
              v-model="newForm.description"
              rows="2"
              placeholder="What will learners master?"
              class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-semibold"
            />
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Difficulty
              </label>
              <select
                v-model="newForm.difficulty"
                class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold bg-white"
              >
                <option value="beginner">Beginner</option>
                <option value="intermediate">Intermediate</option>
                <option value="advanced">Advanced</option>
              </select>
            </div>
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                3D Island Biome
              </label>
              <select
                v-model="newForm.biome"
                class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold bg-white"
              >
                <option v-for="b in BIOME_OPTIONS" :key="b.value" :value="b.value">
                  {{ b.emoji }} {{ b.label }}
                </option>
              </select>
            </div>
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Emoji Icon
              </label>
              <div class="flex gap-1.5">
                <input
                  v-model="newForm.icon_emoji"
                  type="text"
                  class="w-16 text-center px-2 py-2 rounded-xl border-2 border-[#E2E8F0] text-base font-bold"
                />
                <div class="flex flex-wrap gap-1 items-center">
                  <button
                    v-for="e in EMOJI_PRESETS.slice(0, 5)"
                    :key="e"
                    type="button"
                    @click="newForm.icon_emoji = e"
                    class="w-7 h-7 rounded-lg border border-gray-200 hover:bg-emerald-50 cursor-pointer text-sm"
                  >
                    {{ e }}
                  </button>
                </div>
              </div>
            </div>
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Learning Goal (Optional)
              </label>
              <input
                v-model="newForm.learning_goal"
                type="text"
                placeholder="e.g. Hold a 5-minute cafe conversation"
                class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
              />
            </div>
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Tags (comma-separated)
              </label>
              <input
                v-model="newForm.tagsCsv"
                type="text"
                placeholder="programming, fundamentals, interactive"
                class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
              />
            </div>
          </div>

          <div class="flex justify-end pt-2">
            <button
              type="submit"
              :disabled="!newForm.title.trim() || creating"
              class="btn-3d btn-green px-6 py-2.5 text-sm"
            >
              <Plus class="w-4 h-4" />
              {{ creating ? 'Creating...' : 'Create Topic & Open Studio' }}
            </button>
          </div>
        </form>

        <!-- Import Unified JSON -->
        <div v-else class="space-y-4">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <p class="text-xs font-bold text-gray-500">
              Paste Unified Topic JSON (`schema_version: 2`) or upload a `.json` file exported from BrainSprout or IsleMind.
            </p>
            <label class="btn-3d btn-white px-3 py-1.5 text-xs cursor-pointer">
              <Upload class="w-3.5 h-3.5" />
              Choose .json File
              <input type="file" accept=".json,application/json" @change="handleJsonFilePick" class="hidden" />
            </label>
          </div>
          <textarea
            v-model="importJsonText"
            rows="10"
            spellcheck="false"
            placeholder='{ "schema_version": 2, "title": "...", "biome": "meadow", "units": [...] }'
            class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-mono text-xs bg-slate-50"
          />
          <div class="flex justify-end">
            <button
              @click="submitImportJson"
              :disabled="!importJsonText.trim() || creating"
              class="btn-3d btn-green px-6 py-2.5 text-sm"
            >
              <FileJson class="w-4 h-4" />
              {{ creating ? 'Importing...' : 'Import & Open in Studio' }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- EDIT EXISTING TOPIC MODE -->
    <template v-else>
      <div v-if="loading && !topic" class="card-chunky p-10 text-center">
        <div class="text-3xl mb-2 animate-bounce">✏️</div>
        <div class="font-display text-lg font-bold text-[#1E293B]">Opening Lesson Studio...</div>
      </div>

      <div v-else-if="loadError" class="card-chunky p-6 max-w-lg mx-auto text-center space-y-3">
        <h2 class="font-display text-xl font-bold text-rose-600">Could not load topic</h2>
        <p class="text-sm font-semibold text-gray-600">{{ loadError }}</p>
        <RouterLink to="/" class="btn-3d btn-white px-4 py-2 text-xs">Back Home</RouterLink>
      </div>

      <div v-else-if="topic && !canEdit" class="card-chunky p-6 max-w-lg mx-auto text-center space-y-3">
        <h2 class="font-display text-xl font-bold text-[#1E293B]">Read-Only Topic</h2>
        <p class="text-sm font-semibold text-gray-600">
          Only the topic creator can edit "{{ topic.title }}" in Studio.
        </p>
        <div class="flex justify-center gap-2">
          <RouterLink :to="`/topics/${topic.id}`" class="btn-3d btn-green px-4 py-2 text-xs">
            Play Quest Path
          </RouterLink>
          <RouterLink :to="`/topics/${topic.id}/island`" class="btn-3d btn-white px-4 py-2 text-xs">
            Visit 3D Island
          </RouterLink>
        </div>
      </div>

      <div v-else-if="topic" class="space-y-4">
        <!-- Studio Top Bar -->
        <div class="card-chunky p-3.5 sm:p-4 flex flex-wrap items-center justify-between gap-3 bg-white">
          <div class="flex items-center gap-3 min-w-0">
            <RouterLink :to="`/topics/${topic.id}`" class="btn-3d btn-white px-3 py-1.5 text-xs">
              <ArrowLeft class="w-3.5 h-3.5" />
              Back
            </RouterLink>
            <div class="min-w-0">
              <div class="flex items-center gap-2">
                <span class="text-xl">{{ topic.icon_emoji }}</span>
                <h1 class="font-display text-lg sm:text-xl font-bold text-[#1E293B] truncate">
                  {{ topic.title }}
                </h1>
                <span class="px-2 py-0.5 rounded-full text-[10px] font-extrabold uppercase bg-slate-100 text-slate-600">
                  {{ topic.source_type }}
                </span>
              </div>
              <p class="text-xs font-bold text-gray-400">
                Visual Lesson Studio · Unified Quest Path + 3D Archipelago Editor
              </p>
            </div>
          </div>

          <div class="flex flex-wrap items-center gap-2">
            <button
              @click="togglePublish"
              class="btn-3d px-3 py-1.5 text-xs"
              :class="topic.is_public ? 'btn-green' : 'btn-white'"
            >
              {{ topic.is_public ? '🌐 Public' : '🔒 Private' }}
            </button>
            <button @click="inspectPortableJson" class="btn-3d btn-white px-3 py-1.5 text-xs">
              <FileJson class="w-3.5 h-3.5 text-amber-600" />
              v2 JSON
            </button>
            <RouterLink :to="`/topics/${topic.id}`" class="btn-3d btn-white px-3 py-1.5 text-xs">
              <MapIcon class="w-3.5 h-3.5 text-[#10B981]" />
              Quest Path
            </RouterLink>
            <RouterLink :to="`/topics/${topic.id}/island`" class="btn-3d btn-blue px-3 py-1.5 text-xs">
              <Mountain class="w-3.5 h-3.5" />
              3D Island
            </RouterLink>
          </div>
        </div>

        <!-- Status Banner -->
        <div
          v-if="statusBanner"
          class="px-4 py-2.5 rounded-2xl border-2 text-xs sm:text-sm font-extrabold"
          :class="
            statusBanner.kind === 'error'
              ? 'bg-rose-50 border-rose-300 text-rose-800'
              : 'bg-emerald-50 border-emerald-300 text-emerald-800'
          "
        >
          {{ statusBanner.text }}
        </div>

        <!-- Main Studio Two-Column Workspace -->
        <div class="grid grid-cols-1 lg:grid-cols-12 gap-5 items-start">
          <!-- Left Sidebar: Course Outline -->
          <aside class="lg:col-span-4 xl:col-span-3 card-chunky p-3.5 space-y-3 bg-white">
            <button
              @click="selectTopicSettings"
              class="w-full px-3 py-2.5 rounded-xl border-2 text-left text-xs font-extrabold flex items-center justify-between cursor-pointer transition-colors"
              :class="
                selection.kind === 'topic'
                  ? 'border-[#10B981] bg-emerald-50 text-[#059669]'
                  : 'border-[#E2E8F0] hover:bg-slate-50 text-[#1E293B]'
              "
            >
              <span class="inline-flex items-center gap-2">
                <Settings2 class="w-4 h-4" />
                Topic & 3D Biome Settings
              </span>
            </button>

            <div class="flex items-center justify-between pt-1">
              <span class="text-[11px] font-extrabold uppercase tracking-wider text-gray-400">
                Units & Levels ({{ topic.units.length }})
              </span>
              <button
                @click="addUnit"
                :disabled="saving"
                class="px-2.5 py-1 rounded-lg bg-emerald-50 border border-emerald-200 text-[11px] font-extrabold text-[#059669] hover:bg-emerald-100 cursor-pointer inline-flex items-center gap-1"
              >
                <Plus class="w-3 h-3" />
                Add Unit
              </button>
            </div>

            <div v-if="topic.units.length === 0" class="p-4 rounded-xl bg-slate-50 text-center text-xs font-bold text-gray-400">
              No units yet. Click "+ Add Unit" to start!
            </div>

            <div v-for="(unit, uIdx) in topic.units" :key="unit.id" class="space-y-1.5 border-2 border-[#E2E8F0] rounded-2xl p-2.5 bg-[#F8FAFC]">
              <div class="flex items-center gap-1">
                <button
                  @click="selectUnit(unit)"
                  class="flex-1 min-w-0 text-left px-2 py-1.5 rounded-xl text-xs font-extrabold truncate cursor-pointer"
                  :class="
                    selection.kind === 'unit' && selection.unitId === unit.id
                      ? 'bg-emerald-600 text-white'
                      : 'hover:bg-white text-[#1E293B]'
                  "
                  :title="unit.title"
                >
                  🏠 {{ uIdx + 1 }}. {{ unit.title }}
                </button>
                <button
                  @click="moveUnit(uIdx, -1)"
                  :disabled="uIdx === 0"
                  class="p-1 rounded border border-gray-200 bg-white disabled:opacity-35 cursor-pointer"
                  title="Move unit up"
                >
                  <ArrowUp class="w-3 h-3" />
                </button>
                <button
                  @click="moveUnit(uIdx, 1)"
                  :disabled="uIdx === topic.units.length - 1"
                  class="p-1 rounded border border-gray-200 bg-white disabled:opacity-35 cursor-pointer"
                  title="Move unit down"
                >
                  <ArrowDown class="w-3 h-3" />
                </button>
                <button
                  @click="removeUnit(unit.id)"
                  class="p-1 rounded border border-rose-200 bg-white text-rose-500 cursor-pointer"
                  title="Delete unit"
                >
                  <Trash2 class="w-3 h-3" />
                </button>
              </div>

              <!-- Unit's Levels -->
              <div class="pl-2 space-y-1">
                <div
                  v-for="(lvl, lIdx) in unit.levels"
                  :key="lvl.id"
                  class="flex items-center gap-1"
                >
                  <button
                    @click="selectLevel(unit, lvl)"
                    class="flex-1 min-w-0 text-left px-2.5 py-1.5 rounded-xl text-xs font-bold truncate cursor-pointer border"
                    :class="
                      selection.kind === 'level' && selection.levelId === lvl.id
                        ? 'bg-white border-[#10B981] text-[#059669] shadow-xs'
                        : 'bg-white/70 border-transparent hover:border-gray-200 text-gray-700'
                    "
                    :title="lvl.title"
                  >
                    {{ uIdx + 1 }}.{{ lIdx + 1 }} {{ lvl.title }}
                  </button>
                  <button
                    @click="moveLevel(unit, lIdx, -1)"
                    :disabled="lIdx === 0"
                    class="p-1 rounded bg-white border border-gray-200 disabled:opacity-35 cursor-pointer"
                  >
                    <ArrowUp class="w-2.5 h-2.5" />
                  </button>
                  <button
                    @click="moveLevel(unit, lIdx, 1)"
                    :disabled="lIdx === unit.levels.length - 1"
                    class="p-1 rounded bg-white border border-gray-200 disabled:opacity-35 cursor-pointer"
                  >
                    <ArrowDown class="w-2.5 h-2.5" />
                  </button>
                  <button
                    @click="removeLevel(lvl.id)"
                    class="p-1 rounded bg-white border border-rose-200 text-rose-500 cursor-pointer"
                  >
                    <Trash2 class="w-2.5 h-2.5" />
                  </button>
                </div>

                <button
                  @click="addLevel(unit)"
                  class="w-full py-1 rounded-xl border border-dashed border-emerald-300 text-[11px] font-extrabold text-[#059669] hover:bg-emerald-50 cursor-pointer"
                >
                  + Add Level to Unit {{ uIdx + 1 }}
                </button>
              </div>
            </div>
          </aside>

          <!-- Center Editor Canvas -->
          <main class="lg:col-span-8 xl:col-span-9 space-y-4">
            <!-- TOPIC SETTINGS CANVAS -->
            <div v-if="selection.kind === 'topic'" class="card-chunky p-5 sm:p-6 space-y-4 bg-white">
              <div class="flex items-center justify-between gap-2 pb-3 border-b-2 border-[#E2E8F0]">
                <div>
                  <h2 class="font-display text-xl font-bold text-[#1E293B]">
                    Topic & 3D Archipelago Settings
                  </h2>
                  <p class="text-xs font-bold text-gray-500">
                    Controls how this course looks on both the Quest Path and your 3D Island.
                  </p>
                </div>
                <button @click="saveTopicMetadata" :disabled="saving" class="btn-3d btn-green px-4 py-2 text-xs">
                  <Save class="w-4 h-4" />
                  {{ saving ? 'Saving...' : 'Save Topic' }}
                </button>
              </div>

              <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Title *</label>
                  <input
                    v-model="topicDraft.title"
                    type="text"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold"
                  />
                </div>
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Difficulty</label>
                  <select
                    v-model="topicDraft.difficulty"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold bg-white"
                  >
                    <option value="beginner">Beginner</option>
                    <option value="intermediate">Intermediate</option>
                    <option value="advanced">Advanced</option>
                  </select>
                </div>
              </div>

              <div>
                <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Description</label>
                <textarea
                  v-model="topicDraft.description"
                  rows="3"
                  class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
                />
              </div>

              <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">3D Island Biome</label>
                  <select
                    v-model="topicDraft.biome"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold bg-white"
                  >
                    <option v-for="b in BIOME_OPTIONS" :key="b.value" :value="b.value">
                      {{ b.emoji }} {{ b.label }}
                    </option>
                  </select>
                </div>
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Emoji Icon</label>
                  <input
                    v-model="topicDraft.icon_emoji"
                    type="text"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold"
                  />
                </div>
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Accent Color</label>
                  <input
                    v-model="topicDraft.accent_color"
                    type="color"
                    class="w-full h-10 p-1 rounded-xl border-2 border-[#E2E8F0] bg-white cursor-pointer"
                  />
                </div>
              </div>

              <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Learning Goal</label>
                  <input
                    v-model="topicDraft.learning_goal"
                    type="text"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
                  />
                </div>
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
                    Tags (comma-separated)
                  </label>
                  <input
                    v-model="topicDraft.tagsCsv"
                    type="text"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
                  />
                </div>
              </div>
            </div>

            <!-- UNIT SETTINGS CANVAS -->
            <div
              v-else-if="selection.kind === 'unit' && currentUnit"
              class="card-chunky p-5 sm:p-6 space-y-4 bg-white"
            >
              <div class="flex items-center justify-between gap-2 pb-3 border-b-2 border-[#E2E8F0]">
                <div>
                  <h2 class="font-display text-xl font-bold text-[#1E293B]">
                    Unit Settings & 3D Building
                  </h2>
                  <p class="text-xs font-bold text-gray-500">
                    Each unit renders as a themed section on Quest Path and an interactive 3D building on your Island.
                  </p>
                </div>
                <div class="flex gap-2">
                  <button @click="addLevel(currentUnit)" class="btn-3d btn-white px-3.5 py-2 text-xs">
                    <Plus class="w-4 h-4 text-[#10B981]" />
                    Add Level
                  </button>
                  <button @click="saveUnit" :disabled="saving" class="btn-3d btn-green px-4 py-2 text-xs">
                    <Save class="w-4 h-4" />
                    {{ saving ? 'Saving...' : 'Save Unit' }}
                  </button>
                </div>
              </div>

              <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Unit Title *</label>
                  <input
                    v-model="unitDraft.title"
                    type="text"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold"
                  />
                </div>
                <div>
                  <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
                    3D Building Model
                  </label>
                  <select
                    v-model="unitDraft.building_type"
                    class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold bg-white capitalize"
                  >
                    <option v-for="b in BUILDING_OPTIONS" :key="b" :value="b">
                      {{ b.replace(/_/g, ' ') }}
                    </option>
                  </select>
                </div>
              </div>

              <div>
                <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
                  Color Theme
                </label>
                <div class="flex flex-wrap gap-2">
                  <button
                    v-for="theme in THEME_COLORS"
                    :key="theme"
                    type="button"
                    @click="unitDraft.color_theme = theme"
                    class="px-3 py-1.5 rounded-xl border-2 text-xs font-extrabold capitalize cursor-pointer"
                    :class="
                      unitDraft.color_theme === theme
                        ? 'border-[#10B981] bg-emerald-50 text-[#059669]'
                        : 'border-[#E2E8F0] bg-white text-gray-600'
                    "
                  >
                    {{ theme }}
                  </button>
                </div>
              </div>

              <div>
                <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Description</label>
                <textarea
                  v-model="unitDraft.description"
                  rows="3"
                  class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
                />
              </div>

              <div>
                <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
                  Learning Objectives (one per line)
                </label>
                <textarea
                  v-model="unitDraft.objectivesText"
                  rows="3"
                  class="w-full px-3.5 py-2 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
                />
              </div>
            </div>

            <!-- LEVEL EDITOR CANVAS -->
            <div v-else-if="selection.kind === 'level' && currentLevel" class="space-y-4">
              <!-- Level Metadata & Save Header -->
              <div class="card-chunky p-4 sm:p-5 space-y-3 bg-white">
                <div class="flex flex-wrap items-center justify-between gap-2 pb-2.5 border-b-2 border-[#E2E8F0]">
                  <div>
                    <span class="text-[11px] font-extrabold uppercase tracking-wide text-[#059669]">
                      {{ currentUnit?.title }}
                    </span>
                    <h2 class="font-display text-xl font-bold text-[#1E293B]">
                      {{ levelDraft.title || 'Untitled Level' }}
                    </h2>
                  </div>
                  <button @click="saveLevel" :disabled="saving" class="btn-3d btn-green px-4 py-2 text-xs">
                    <Save class="w-4 h-4" />
                    {{ saving ? 'Saving Level...' : 'Save Level' }}
                  </button>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-12 gap-3">
                  <div class="md:col-span-4">
                    <label class="block text-[11px] font-extrabold uppercase text-gray-500 mb-1">
                      Level Title *
                    </label>
                    <input
                      v-model="levelDraft.title"
                      type="text"
                      class="w-full px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-sm font-bold"
                    />
                  </div>
                  <div class="md:col-span-4">
                    <label class="block text-[11px] font-extrabold uppercase text-gray-500 mb-1">
                      Subtitle
                    </label>
                    <input
                      v-model="levelDraft.subtitle"
                      type="text"
                      class="w-full px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-sm font-semibold"
                    />
                  </div>
                  <div class="md:col-span-2">
                    <label class="block text-[11px] font-extrabold uppercase text-gray-500 mb-1">
                      Type
                    </label>
                    <select
                      v-model="levelDraft.level_type"
                      class="w-full px-2.5 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-xs font-bold bg-white"
                    >
                      <option value="lesson">Lesson</option>
                      <option value="practice">Practice</option>
                      <option value="boss_review">Boss Review</option>
                    </select>
                  </div>
                  <div class="md:col-span-2">
                    <label class="block text-[11px] font-extrabold uppercase text-gray-500 mb-1">
                      XP Reward
                    </label>
                    <input
                      v-model.number="levelDraft.xp_reward"
                      type="number"
                      min="10"
                      max="100"
                      class="w-full px-2.5 py-1.5 rounded-xl border-2 border-[#E2E8F0] text-xs font-bold"
                    />
                  </div>
                </div>
              </div>

              <!-- Sub-Tabs: Concept Cards & Blocks | Quizzes & Exercises | Live Preview -->
              <div class="flex flex-wrap gap-2">
                <button
                  @click="levelTab = 'cards'"
                  class="px-4 py-2 rounded-2xl border-2 text-xs font-extrabold inline-flex items-center gap-1.5 cursor-pointer"
                  :class="
                    levelTab === 'cards'
                      ? 'bg-[#10B981] text-white border-[#059669]'
                      : 'bg-white text-gray-600 border-[#E2E8F0]'
                  "
                >
                  <BookOpen class="w-4 h-4" />
                  Concept Cards & Blocks ({{ levelDraft.concept_cards.length }})
                </button>
                <button
                  @click="levelTab = 'exercises'"
                  class="px-4 py-2 rounded-2xl border-2 text-xs font-extrabold inline-flex items-center gap-1.5 cursor-pointer"
                  :class="
                    levelTab === 'exercises'
                      ? 'bg-[#10B981] text-white border-[#059669]'
                      : 'bg-white text-gray-600 border-[#E2E8F0]'
                  "
                >
                  <Layers class="w-4 h-4" />
                  Quizzes & Exercises ({{ levelDraft.exercises.length }})
                </button>
                <button
                  @click="levelTab = 'preview'"
                  class="px-4 py-2 rounded-2xl border-2 text-xs font-extrabold inline-flex items-center gap-1.5 cursor-pointer"
                  :class="
                    levelTab === 'preview'
                      ? 'bg-[#1E293B] text-white border-[#1E293B]'
                      : 'bg-white text-gray-600 border-[#E2E8F0]'
                  "
                >
                  <Eye class="w-4 h-4" />
                  Live Preview
                </button>
              </div>

              <ConceptCardEditor
                v-if="levelTab === 'cards'"
                :cards="levelDraft.concept_cards"
                @update:cards="(val) => (levelDraft.concept_cards = val)"
              />

              <ExerciseListEditor
                v-else-if="levelTab === 'exercises'"
                :exercises="levelDraft.exercises"
                @update:exercises="(val) => (levelDraft.exercises = val)"
              />

              <!-- LIVE PREVIEW -->
              <div v-else class="space-y-5">
                <div class="card-chunky p-4 bg-emerald-50 border-emerald-200 flex items-center justify-between">
                  <span class="text-xs font-extrabold text-[#059669] inline-flex items-center gap-1.5">
                    <Sparkles class="w-4 h-4" />
                    Live Player Preview — click Save Level above to persist changes.
                  </span>
                </div>

                <div
                  v-for="card in levelDraft.concept_cards"
                  :key="card.id"
                  class="card-chunky p-5 sm:p-6 bg-white"
                >
                  <ConceptCardView
                    :card="card"
                    :image-url="currentLevel.image_url"
                    :image-status="currentLevel.image_status"
                    :can-generate-image="false"
                  />
                </div>

                <div
                  v-for="ex in levelDraft.exercises"
                  :key="ex.id"
                  class="card-chunky p-5 sm:p-6 bg-white"
                >
                  <MultipleChoiceEx
                    v-if="ex.type === 'multiple_choice'"
                    :exercise="ex"
                    :selected-index="previewMcSelected[ex.id] ?? null"
                    :checked="false"
                    @select="(i) => (previewMcSelected[ex.id] = i)"
                  />
                  <FillBlankEx
                    v-else-if="ex.type === 'fill_blank'"
                    :exercise="ex"
                    :checked="false"
                    @update="() => {}"
                  />
                  <MatchPairsEx
                    v-else-if="ex.type === 'match_pairs'"
                    :exercise="ex"
                    :checked="false"
                    @completed="() => {}"
                  />
                  <OrderSequenceEx
                    v-else-if="ex.type === 'order_sequence'"
                    :exercise="ex"
                    :checked="false"
                    @update="() => {}"
                  />
                  <TrueFalseSpotEx
                    v-else-if="ex.type === 'true_false_spot'"
                    :exercise="ex"
                    :selected="previewTfSelected[ex.id] ?? null"
                    :checked="false"
                    @select="(v) => (previewTfSelected[ex.id] = v)"
                  />
                  <GuidedActivityEx
                    v-else-if="ex.type === 'guided_activity'"
                    :exercise="ex"
                    :checked="false"
                  />
                </div>
              </div>
            </div>
          </main>
        </div>
      </div>
    </template>

    <!-- Portable v2 JSON Modal -->
    <JsonInspectorModal
      :open="showJsonModal"
      title="Unified Topic JSON (v2)"
      :data="jsonModalData"
      @close="showJsonModal = false"
    />
    <div
      v-if="showJsonModal && jsonModalData"
      class="fixed bottom-6 right-6 z-[60]"
    >
      <button @click="downloadPortableJson" class="btn-3d btn-green px-4 py-2 text-xs shadow-lg">
        <Download class="w-4 h-4" />
        Download .json File
      </button>
    </div>
  </div>
</template>
