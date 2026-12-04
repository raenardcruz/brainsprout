<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import {
  KeyRound,
  Sparkles,
  Plus,
  Trash2,
  Pencil,
  Check,
  X,
  Volume2,
  Cloud,
  HardDrive,
  Search,
  AlertCircle,
  CheckCircle2,
  Users,
  RefreshCw,
  ShieldCheck,
  Clock,
  Music,
  SkipBack,
  SkipForward,
  Box,
  Upload,
} from 'lucide-vue-next';
import AssetPreview3D from '../components/island/AssetPreview3D.vue';
import AccountAdminPanel from '../components/AccountAdminPanel.vue';
import SuperAdminAccountsPanel from '../components/SuperAdminAccountsPanel.vue';
import { useSettingsStore } from '../stores/settings';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import { apiRequest, apiUpload } from '../api/client';
import type {
  AdminUserSummary,
  AiModel,
  Custom3dModelDto,
  DiscoveredModel,
  LearnerAgeBand,
  PracticeMode,
  UserProfile,
} from '../types';

const settingsStore = useSettingsStore();
const auth = useAuthStore();
const audio = useAudioStore();

const isAdmin = computed(() => Boolean(auth.user?.is_admin));
const textModels = computed(() => settingsStore.models.filter((m) => m.model_type === 'text'));
const imageModels = computed(() => settingsStore.models.filter((m) => m.model_type === 'image'));

// AI Settings Form
const geminiKeyInput = ref('');
const activeTextModelId = ref('');
const activeImageModelId = ref('');
const imageMode = ref<'auto' | 'off'>('auto');
const maxImagesPerUnit = ref(2);

// Storage / Cloudflare R2 Form
const storageProvider = ref<'local' | 'r2'>('local');
const r2AccountId = ref('');
const r2BucketName = ref('');
const r2AccessKeyId = ref('');
const r2SecretAccessKey = ref('');
const r2PublicBaseUrl = ref('');

// Personal Preferences
const displayName = ref('');
const dailyXpGoal = ref(50);
const learnerAgeBand = ref<LearnerAgeBand>('general');
const practiceMode = ref<PracticeMode>('cozy');
const weeklyStreakGoal = ref(4);

// Model Manager
const newModelId = ref('');
const newDisplayName = ref('');
const newModelType = ref<'text' | 'image'>('text');
const newModelNotes = ref('');
const editingId = ref<string | null>(null);
const editDisplayName = ref('');
const editNotes = ref('');
const discovered = ref<DiscoveredModel[]>([]);
const discovering = ref(false);

const statusMsg = ref<{ type: 'ok' | 'err'; text: string } | null>(null);
const savingAi = ref(false);
const testingGemini = ref(false);
const testingR2 = ref(false);

// Admin User Approvals
const adminUsers = ref<AdminUserSummary[]>([]);
const loadingUsers = ref(false);
const updatingUserId = ref<string | null>(null);
const pendingUsersCount = computed(
  () => adminUsers.value.filter((u) => !u.is_admin && !u.ai_approved).length,
);

async function fetchAdminUsers() {
  if (!isAdmin.value) return;
  loadingUsers.value = true;
  try {
    adminUsers.value = await apiRequest<AdminUserSummary[]>('/admin/users');
  } catch (err) {
    statusMsg.value = {
      type: 'err',
      text: err instanceof Error ? err.message : 'Failed to load users',
    };
  } finally {
    loadingUsers.value = false;
  }
}

async function setUserApproval(u: AdminUserSummary, approve: boolean) {
  updatingUserId.value = u.id;
  statusMsg.value = null;
  try {
    const updated = await apiRequest<AdminUserSummary>(`/admin/users/${u.id}/approval`, {
      method: 'PATCH',
      body: JSON.stringify({ ai_approved: approve }),
    });
    const idx = adminUsers.value.findIndex((item) => item.id === u.id);
    if (idx !== -1) adminUsers.value[idx] = updated;
    if (approve) {
      audio.sfx.playCorrect(1);
      statusMsg.value = {
        type: 'ok',
        text: `Approved @${updated.username} to generate topics and use Sprout AI chat.`,
      };
    } else {
      audio.sfx.playClick();
      statusMsg.value = {
        type: 'ok',
        text: `Revoked topic generation & AI chat access for @${updated.username}.`,
      };
    }
  } catch (err) {
    audio.sfx.playWrong();
    statusMsg.value = {
      type: 'err',
      text: err instanceof Error ? err.message : 'Failed to update user approval',
    };
  } finally {
    updatingUserId.value = null;
  }
}

function hydrateForm() {
  const s = settingsStore.settings;
  if (s) {
    activeTextModelId.value = s.active_text_model_id;
    activeImageModelId.value = s.active_image_model_id;
    imageMode.value = s.image_generation_mode;
    maxImagesPerUnit.value = s.max_images_per_unit;
    storageProvider.value = s.image_storage_provider;
    r2AccountId.value = s.r2_account_id || '';
    r2BucketName.value = s.r2_bucket_name || '';
    r2PublicBaseUrl.value = s.r2_public_base_url || '';
  }
  if (auth.user) {
    displayName.value = auth.user.display_name;
    dailyXpGoal.value = auth.user.daily_xp_goal;
    learnerAgeBand.value = auth.user.learner_age_band || 'general';
    practiceMode.value = auth.user.practice_mode || 'cozy';
    weeklyStreakGoal.value = auth.user.weekly_streak_goal || 4;
  }
}

watch(() => settingsStore.settings, hydrateForm, { immediate: true });

onMounted(async () => {
  await Promise.all([
    settingsStore.fetchAll(),
    isAdmin.value ? fetchAdminUsers() : Promise.resolve(),
    isAdmin.value ? fetchAdminModels() : Promise.resolve(),
  ]);
  hydrateForm();
});

// Admin 3D Models Manager
const custom3dModels = ref<Custom3dModelDto[]>([]);
const loading3dModels = ref(false);
const uploading3dModel = ref(false);
const model3dFile = ref<File | null>(null);
const model3dForm = ref({
  name: '',
  description: '',
  wood_cost: 25,
  stone_cost: 10,
  scale: 1.0,
  y_offset: 0.0,
});
const editing3dId = ref<string | null>(null);
const edit3dForm = ref({ name: '', wood_cost: 25, stone_cost: 10 });

async function fetchAdminModels() {
  if (!isAdmin.value) return;
  loading3dModels.value = true;
  try {
    custom3dModels.value = await apiRequest<Custom3dModelDto[]>('/admin/models-3d');
  } finally {
    loading3dModels.value = false;
  }
}

function onPick3dFile(e: Event) {
  const input = e.target as HTMLInputElement;
  model3dFile.value = input.files?.[0] ?? null;
  if (model3dFile.value && !model3dForm.value.name.trim()) {
    model3dForm.value.name = model3dFile.value.name.replace(/\.(glb|gltf)$/i, '');
  }
}

async function handleUpload3dModel() {
  if (!model3dFile.value || !model3dForm.value.name.trim() || uploading3dModel.value) return;
  uploading3dModel.value = true;
  statusMsg.value = null;
  try {
    const fd = new FormData();
    fd.append('name', model3dForm.value.name.trim());
    fd.append('description', model3dForm.value.description.trim());
    fd.append('wood_cost', String(model3dForm.value.wood_cost));
    fd.append('stone_cost', String(model3dForm.value.stone_cost));
    fd.append('scale', String(model3dForm.value.scale));
    fd.append('y_offset', String(model3dForm.value.y_offset));
    fd.append('file', model3dFile.value);

    const created = await apiUpload<Custom3dModelDto>('/admin/models-3d', fd);
    custom3dModels.value = [created, ...custom3dModels.value];
    model3dFile.value = null;
    model3dForm.value = { name: '', description: '', wood_cost: 25, stone_cost: 10, scale: 1.0, y_offset: 0.0 };
    audio.sfx.playUnitReady();
    statusMsg.value = { type: 'ok', text: `Uploaded 3D landmark model "${created.name}"!` };
  } catch (err) {
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : '3D model upload failed' };
  } finally {
    uploading3dModel.value = false;
  }
}

function startEdit3dModel(m: Custom3dModelDto) {
  editing3dId.value = m.id;
  edit3dForm.value = { name: m.name, wood_cost: m.wood_cost, stone_cost: m.stone_cost };
}

async function saveEdit3dModel(id: string) {
  try {
    const updated = await apiRequest<Custom3dModelDto>(`/admin/models-3d/${id}`, {
      method: 'PUT',
      body: JSON.stringify(edit3dForm.value),
    });
    const idx = custom3dModels.value.findIndex((x) => x.id === id);
    if (idx !== -1) custom3dModels.value[idx] = updated;
    editing3dId.value = null;
    audio.sfx.playSelect();
  } catch (err) {
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'Could not update model' };
  }
}

async function delete3dModel(id: string) {
  if (!window.confirm('Delete this custom 3D model?')) return;
  try {
    await apiRequest(`/admin/models-3d/${id}`, { method: 'DELETE' });
    custom3dModels.value = custom3dModels.value.filter((x) => x.id !== id);
    audio.sfx.playClick();
  } catch (err) {
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'Could not delete 3D model' };
  }
}

async function saveAiAndStorageSettings() {
  savingAi.value = true;
  statusMsg.value = null;
  try {
    await settingsStore.updateSettings({
      gemini_api_key: geminiKeyInput.value.trim() || undefined,
      active_text_model_id: activeTextModelId.value,
      active_image_model_id: activeImageModelId.value,
      image_generation_mode: imageMode.value,
      max_images_per_unit: maxImagesPerUnit.value,
      image_storage_provider: storageProvider.value,
      r2_account_id: r2AccountId.value.trim(),
      r2_bucket_name: r2BucketName.value.trim(),
      r2_access_key_id: r2AccessKeyId.value.trim() || undefined,
      r2_secret_access_key: r2SecretAccessKey.value.trim() || undefined,
      r2_public_base_url: r2PublicBaseUrl.value.trim(),
    });
    geminiKeyInput.value = '';
    r2AccessKeyId.value = '';
    r2SecretAccessKey.value = '';
    audio.sfx.playCorrect(1);
    statusMsg.value = { type: 'ok', text: 'Global AI & Storage settings saved!' };
  } catch (err) {
    audio.sfx.playWrong();
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'Save failed' };
  } finally {
    savingAi.value = false;
  }
}

async function runGeminiTest() {
  testingGemini.value = true;
  statusMsg.value = null;
  try {
    const res = await settingsStore.testGemini(geminiKeyInput.value.trim(), activeTextModelId.value);
    audio.sfx.playCorrect(2);
    statusMsg.value = { type: 'ok', text: `Gemini (${res.model}): "${res.reply}"` };
  } catch (err) {
    audio.sfx.playWrong();
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'Gemini test failed' };
  } finally {
    testingGemini.value = false;
  }
}

async function runR2Test() {
  testingR2.value = true;
  statusMsg.value = null;
  try {
    const res = await settingsStore.testR2({
      r2_account_id: r2AccountId.value.trim(),
      r2_bucket_name: r2BucketName.value.trim(),
      r2_access_key_id: r2AccessKeyId.value.trim() || undefined,
      r2_secret_access_key: r2SecretAccessKey.value.trim() || undefined,
    });
    audio.sfx.playCorrect(2);
    statusMsg.value = { type: 'ok', text: res.message };
  } catch (err) {
    audio.sfx.playWrong();
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'R2 test failed' };
  } finally {
    testingR2.value = false;
  }
}

async function createModel() {
  if (!newModelId.value.trim() || !newDisplayName.value.trim()) return;
  statusMsg.value = null;
  try {
    await settingsStore.addModel({
      model_id: newModelId.value.trim(),
      display_name: newDisplayName.value.trim(),
      model_type: newModelType.value,
      notes: newModelNotes.value.trim(),
    });
    audio.sfx.playCorrect(1);
    newModelId.value = '';
    newDisplayName.value = '';
    newModelNotes.value = '';
  } catch (err) {
    audio.sfx.playWrong();
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'Could not add model' };
  }
}

function startEdit(m: AiModel) {
  editingId.value = m.id;
  editDisplayName.value = m.display_name;
  editNotes.value = m.notes;
}

async function saveEdit(id: string) {
  await settingsStore.updateModel(id, {
    display_name: editDisplayName.value.trim(),
    notes: editNotes.value.trim(),
  });
  editingId.value = null;
  audio.sfx.playSelect();
}

async function removeModel(id: string) {
  statusMsg.value = null;
  try {
    await settingsStore.deleteModel(id);
    audio.sfx.playClick();
  } catch (err) {
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'Delete failed' };
  }
}

async function fetchLiveModels() {
  discovering.value = true;
  statusMsg.value = null;
  try {
    discovered.value = await settingsStore.discoverModels();
    audio.sfx.playSelect();
  } catch (err) {
    statusMsg.value = { type: 'err', text: err instanceof Error ? err.message : 'Discovery failed' };
  } finally {
    discovering.value = false;
  }
}

async function quickRegisterDiscovered(d: DiscoveredModel) {
  await settingsStore.addModel({
    model_id: d.model_id,
    display_name: d.display_name,
    model_type: d.suggested_type,
    notes: d.description.slice(0, 120),
  });
  d.already_registered = true;
  audio.sfx.playCorrect(1);
}

async function savePersonalPrefs() {
  const updated = await apiRequest<UserProfile>('/auth/me/preferences', {
    method: 'PATCH',
    body: JSON.stringify({
      display_name: displayName.value.trim(),
      daily_xp_goal: dailyXpGoal.value,
      learner_age_band: learnerAgeBand.value,
      practice_mode: practiceMode.value,
      weekly_streak_goal: weeklyStreakGoal.value,
      sound_enabled: audio.enabled,
      sound_volume: audio.volume,
      bgm_enabled: audio.bgmEnabled,
      bgm_volume: audio.bgmVolume,
    }),
  });
  auth.user = updated;
  audio.syncFromUser(
    updated.sound_enabled,
    updated.sound_volume,
    updated.bgm_enabled,
    updated.bgm_volume,
  );
  audio.sfx.playCorrect(1);
  statusMsg.value = { type: 'ok', text: 'Personal preferences saved!' };
}
</script>

<template>
  <div class="max-w-4xl mx-auto px-4 py-5 sm:py-8 space-y-6 sm:space-y-8">
    <div>
      <h1 class="font-display text-3xl font-bold">Settings</h1>
      <p class="text-sm font-semibold text-gray-500">
        Configure Gemini AI models, selective image generation, Cloudflare R2 storage, and sound effects.
      </p>
    </div>

    <div
      v-if="statusMsg"
      class="p-4 rounded-2xl border-2 flex items-center gap-2.5 text-sm font-bold"
      :class="
        statusMsg.type === 'ok'
          ? 'bg-green-50 border-[#10B981] text-[#065F46]'
          : 'bg-rose-50 border-[#EF4444] text-rose-700'
      "
    >
      <CheckCircle2 v-if="statusMsg.type === 'ok'" class="w-5 h-5 shrink-0" />
      <AlertCircle v-else class="w-5 h-5 shrink-0" />
      <span>{{ statusMsg.text }}</span>
    </div>

    <SuperAdminAccountsPanel v-if="auth.isPlatformAdmin" />
    <AccountAdminPanel v-if="auth.isAccountAdmin" />

    <!-- Personal Preferences -->
    <section class="card-chunky p-4 sm:p-6 space-y-5">
      <div class="flex items-center gap-2 font-display text-xl font-bold">
        <Volume2 class="w-5 h-5 text-[#10B981]" />
        Learner & Sound Preferences
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Display Name</label>
          <input
            v-model="displayName"
            type="text"
            class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-bold text-sm outline-none focus:border-[#10B981]"
          />
        </div>
        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Daily XP Goal</label>
          <select
            v-model.number="dailyXpGoal"
            class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-bold text-sm bg-white outline-none focus:border-[#10B981]"
          >
            <option :value="20">Casual (20 XP / day)</option>
            <option :value="50">Regular (50 XP / day)</option>
            <option :value="100">Serious (100 XP / day)</option>
            <option :value="200">Insane (200 XP / day)</option>
          </select>
        </div>
        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
            Learner Age & Reading Level
          </label>
          <select
            v-model="learnerAgeBand"
            class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-bold text-sm bg-white outline-none focus:border-[#10B981]"
          >
            <option value="ages_6_8">Ages 6–8 (Grades 1–3 · Short & Concrete)</option>
            <option value="ages_9_11">Ages 9–11 (Grades 4–6 · Clear & Guided)</option>
            <option value="ages_12_14">Ages 12–14 (Grades 7–9 · Curious & Applied)</option>
            <option value="general">General (High School & Adult)</option>
          </select>
        </div>
        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
            Weekly Consistency Goal
          </label>
          <select
            v-model.number="weeklyStreakGoal"
            class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-bold text-sm bg-white outline-none focus:border-[#10B981]"
          >
            <option :value="2">Gentle (2 days / week)</option>
            <option :value="3">Balanced (3 days / week)</option>
            <option :value="4">Steady (4 days / week)</option>
            <option :value="5">School Week (5 days / week)</option>
            <option :value="7">Daily Explorer (7 days / week)</option>
          </select>
          <p v-if="auth.user" class="text-[11px] font-bold text-sky-700 mt-1">
            This week: {{ auth.user.weekly_active_days }}/{{ weeklyStreakGoal }} days · ❄️ {{ auth.user.streak_freezes_remaining }} Auto-Freeze available
          </p>
        </div>
      </div>

      <!-- Practice Mode Selector -->
      <div class="space-y-2">
        <label class="block text-xs font-extrabold uppercase text-gray-500">Practice Mode</label>
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <button
            type="button"
            @click="practiceMode = 'cozy'; audio.sfx.playSelect()"
            class="p-3.5 rounded-2xl border-2 text-left transition-all cursor-pointer"
            :class="
              practiceMode === 'cozy'
                ? 'border-[#10B981] bg-emerald-50/70'
                : 'border-[#E2E8F0] bg-white hover:bg-gray-50'
            "
          >
            <div class="font-extrabold text-sm text-[#065F46]">🌱 Cozy Mode (Recommended for Kids)</div>
            <div class="text-xs font-semibold text-gray-600 mt-0.5">
              Unlimited gentle retries, helpful hints on retry, and no heart lockouts.
            </div>
          </button>
          <button
            type="button"
            @click="practiceMode = 'challenge'; audio.sfx.playSelect()"
            class="p-3.5 rounded-2xl border-2 text-left transition-all cursor-pointer"
            :class="
              practiceMode === 'challenge'
                ? 'border-rose-400 bg-rose-50/70'
                : 'border-[#E2E8F0] bg-white hover:bg-gray-50'
            "
          >
            <div class="font-extrabold text-sm text-rose-800">❤️ Challenge Mode</div>
            <div class="text-xs font-semibold text-gray-600 mt-0.5">
              5 hearts per level for high-stakes mastery practice.
            </div>
          </button>
        </div>
      </div>

      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4 p-4 rounded-2xl bg-gray-50 border border-gray-200">
        <div class="flex items-center gap-3">
          <button
            type="button"
            @click="audio.toggleMute()"
            class="px-4 py-2 rounded-xl font-extrabold text-xs cursor-pointer"
            :class="audio.enabled ? 'bg-[#10B981] text-white' : 'bg-gray-200 text-gray-600'"
          >
            {{ audio.enabled ? 'SFX ON' : 'SFX MUTED' }}
          </button>
          <span class="text-sm font-bold text-gray-700">Game Sound Effects</span>
        </div>
        <div class="flex flex-wrap items-center gap-3">
          <input
            type="range"
            min="0"
            max="1"
            step="0.05"
            :value="audio.volume"
            @input="(e) => audio.updateSettings(audio.enabled, Number((e.target as HTMLInputElement).value), false)"
            class="accent-[#10B981] w-32 flex-1 sm:flex-initial"
          />
          <button
            type="button"
            @click="audio.sfx.playLevelComplete()"
            class="btn-3d btn-white px-3 py-1.5 text-xs shrink-0"
          >
            Test SFX
          </button>
        </div>
      </div>

      <!-- Island Background Music -->
      <div class="flex flex-col gap-3 p-4 rounded-2xl bg-sky-50/70 border border-sky-200">
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
          <div class="flex items-center gap-3">
            <button
              type="button"
              @click="audio.toggleBgm()"
              class="px-4 py-2 rounded-xl font-extrabold text-xs cursor-pointer inline-flex items-center gap-1.5"
              :class="audio.bgmEnabled ? 'bg-[#0EA5E9] text-white' : 'bg-gray-200 text-gray-600'"
            >
              <Music class="w-3.5 h-3.5" />
              {{ audio.bgmEnabled ? 'BGM ON' : 'BGM MUTED' }}
            </button>
            <div>
              <span class="text-sm font-bold text-gray-700 block">3D Island Background Music</span>
              <span v-if="audio.currentBgmTrack" class="text-xs font-semibold text-sky-700">
                Track: {{ audio.currentBgmTrack.title }}
              </span>
            </div>
          </div>
          <div class="flex items-center gap-3">
            <input
              type="range"
              min="0"
              max="1"
              step="0.05"
              :value="audio.bgmVolume"
              @input="(e) => audio.updateBgmSettings(audio.bgmEnabled, Number((e.target as HTMLInputElement).value), false)"
              class="accent-[#0EA5E9] w-32 flex-1 sm:flex-initial"
            />
            <span class="text-xs font-extrabold text-sky-700 w-10 text-right">
              {{ Math.round(audio.bgmVolume * 100) }}%
            </span>
          </div>
        </div>

        <div
          v-if="audio.bgmTracks.length > 1"
          class="flex flex-wrap items-center justify-between gap-2 pt-3 border-t border-sky-200/70"
        >
          <span class="text-xs font-extrabold text-sky-800">BGM Track</span>
          <div class="flex items-center gap-2 flex-1 sm:flex-initial justify-end">
            <button
              type="button"
              @click="audio.prevBgmTrack()"
              class="p-1.5 rounded-xl bg-white border border-sky-200 text-sky-700 hover:bg-sky-100 cursor-pointer"
              title="Previous track"
            >
              <SkipBack class="w-3.5 h-3.5" />
            </button>
            <select
              :value="audio.currentBgmTrackId"
              @change="(e) => audio.selectBgmTrack((e.target as HTMLSelectElement).value)"
              class="px-3 py-1.5 rounded-xl bg-white border border-sky-200 text-xs font-bold text-gray-700 focus:outline-none focus:ring-2 focus:ring-[#0EA5E9]"
            >
              <option v-for="track in audio.bgmTracks" :key="track.id" :value="track.id">
                {{ track.title }}
              </option>
            </select>
            <button
              type="button"
              @click="audio.nextBgmTrack()"
              class="p-1.5 rounded-xl bg-white border border-sky-200 text-sky-700 hover:bg-sky-100 cursor-pointer"
              title="Next track"
            >
              <SkipForward class="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      </div>

      <div class="flex justify-end">
        <button @click="savePersonalPrefs" class="btn-3d btn-green px-5 py-2.5 text-xs">
          Save Preferences
        </button>
      </div>
    </section>

    <!-- Admin User Access & AI Approvals -->
    <section v-if="isAdmin" class="card-chunky p-6 space-y-5">
      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <div class="flex items-center gap-2 font-display text-xl font-bold">
            <Users class="w-5 h-5 text-[#0EA5E9]" />
            User Access & AI Approvals
            <span
              v-if="pendingUsersCount > 0"
              class="px-2.5 py-0.5 rounded-full bg-amber-100 text-amber-800 text-xs font-extrabold"
            >
              {{ pendingUsersCount }} pending
            </span>
          </div>
          <p class="text-xs font-bold text-gray-500 mt-0.5">
            Newly registered users can play shared topics right away. Approve users here to enable topic generation and Sprout AI chat.
          </p>
        </div>

        <button
          type="button"
          :disabled="loadingUsers"
          @click="fetchAdminUsers"
          class="btn-3d btn-white px-4 py-2 text-xs shrink-0"
        >
          <RefreshCw class="w-3.5 h-3.5" :class="{ 'animate-spin': loadingUsers }" />
          {{ loadingUsers ? 'Refreshing...' : 'Refresh' }}
        </button>
      </div>

      <div v-if="loadingUsers && adminUsers.length === 0" class="space-y-2">
        <div v-for="n in 3" :key="n" class="h-16 rounded-2xl bg-gray-100 animate-pulse" />
      </div>

      <div v-else-if="adminUsers.length === 0" class="text-sm font-bold text-gray-500 py-4 text-center">
        No registered users found.
      </div>

      <div v-else class="space-y-2">
        <div
          v-for="u in adminUsers"
          :key="u.id"
          class="p-3.5 rounded-2xl border-2 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
          :class="!u.is_admin && !u.ai_approved ? 'border-amber-200 bg-amber-50/40' : 'border-gray-100 bg-white'"
        >
          <div class="space-y-0.5 min-w-0">
            <div class="flex items-center gap-2 flex-wrap">
              <span class="font-extrabold text-sm text-[#1E293B]">{{ u.display_name }}</span>
              <code class="text-xs px-2 py-0.5 rounded bg-gray-100 text-gray-700">@{{ u.username }}</code>
              <span
                v-if="u.is_admin"
                class="inline-flex items-center gap-1 text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-purple-100 text-purple-700"
              >
                <ShieldCheck class="w-3 h-3" />
                Admin
              </span>
              <span
                v-else-if="u.ai_approved"
                class="inline-flex items-center gap-1 text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-green-100 text-[#065F46]"
              >
                <CheckCircle2 class="w-3 h-3" />
                AI Approved
              </span>
              <span
                v-else
                class="inline-flex items-center gap-1 text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-amber-100 text-amber-800"
              >
                <Clock class="w-3 h-3" />
                Pending Approval
              </span>
            </div>
            <div class="text-xs font-semibold text-gray-500 truncate">
              {{ u.email }} • {{ u.topics_created }} topic{{ u.topics_created === 1 ? '' : 's' }} created • {{ u.total_xp }} XP
            </div>
          </div>

          <div class="shrink-0">
            <span v-if="u.is_admin" class="text-xs font-extrabold text-gray-400">
              Always enabled
            </span>
            <button
              v-else-if="!u.ai_approved"
              type="button"
              :disabled="updatingUserId === u.id"
              @click="setUserApproval(u, true)"
              class="btn-3d btn-green px-4 py-2 text-xs"
            >
              {{ updatingUserId === u.id ? 'Approving...' : 'Approve' }}
            </button>
            <button
              v-else
              type="button"
              :disabled="updatingUserId === u.id"
              @click="setUserApproval(u, false)"
              class="btn-3d btn-white px-4 py-2 text-xs"
            >
              {{ updatingUserId === u.id ? 'Updating...' : 'Revoke' }}
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- Global AI & Storage Config (Admin editable, read-only info for standard users) -->
    <section class="card-chunky p-4 sm:p-6 space-y-6">
      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-2">
        <div class="flex items-center gap-2 font-display text-xl font-bold">
          <KeyRound class="w-5 h-5 text-[#0EA5E9] shrink-0" />
          Global Gemini AI & Image Storage
        </div>
        <span
          v-if="!isAdmin"
          class="text-xs font-extrabold px-3 py-1 rounded-full bg-gray-100 text-gray-500 self-start sm:self-auto"
        >
          Admin-managed (Read Only)
        </span>
      </div>

      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div class="md:col-span-2 space-y-1.5">
          <label class="block text-xs font-extrabold uppercase text-gray-500">
            Gemini API Key
            <span v-if="settingsStore.settings?.gemini_api_key_hint" class="text-sky-600 ml-2">
              (Saved: {{ settingsStore.settings.gemini_api_key_hint }})
            </span>
            <span v-else-if="settingsStore.settings?.using_env_gemini_fallback" class="text-amber-600 ml-2">
              (Using .env GEMINI_API_KEY fallback)
            </span>
          </label>
          <div class="flex flex-col sm:flex-row gap-2">
            <input
              v-model="geminiKeyInput"
              type="password"
              :disabled="!isAdmin"
              :placeholder="settingsStore.settings?.has_gemini_api_key ? 'Enter new key to replace saved key...' : 'AIza...'"
              class="flex-1 min-w-0 px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-bold text-sm outline-none focus:border-[#0EA5E9] disabled:bg-gray-50"
            />
            <button
              v-if="isAdmin"
              type="button"
              :disabled="testingGemini"
              @click="runGeminiTest"
              class="btn-3d btn-white px-4 py-2.5 text-xs shrink-0"
            >
              {{ testingGemini ? 'Testing...' : 'Test Key' }}
            </button>
          </div>
        </div>

        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
            Active Text Generation Model
          </label>
          <select
            v-model="activeTextModelId"
            :disabled="!isAdmin"
            class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-bold text-sm bg-white disabled:bg-gray-50"
          >
            <option v-for="m in textModels" :key="m.id" :value="m.model_id">
              {{ m.display_name }} ({{ m.model_id }})
            </option>
          </select>
        </div>

        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
            Active Image Generation Model
          </label>
          <select
            v-model="activeImageModelId"
            :disabled="!isAdmin"
            class="w-full px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] font-bold text-sm bg-white disabled:bg-gray-50"
          >
            <option v-for="m in imageModels" :key="m.id" :value="m.model_id">
              {{ m.display_name }} ({{ m.model_id }})
            </option>
          </select>
        </div>

        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
            Selective Level Images (Token Saver)
          </label>
          <div class="grid grid-cols-2 gap-2">
            <button
              type="button"
              :disabled="!isAdmin"
              @click="imageMode = 'auto'"
              class="py-2 rounded-xl border-2 font-extrabold text-xs cursor-pointer"
              :class="imageMode === 'auto' ? 'border-[#10B981] bg-green-50 text-[#059669]' : 'border-[#E2E8F0] text-gray-500'"
            >
              Smart Auto
            </button>
            <button
              type="button"
              :disabled="!isAdmin"
              @click="imageMode = 'off'"
              class="py-2 rounded-xl border-2 font-extrabold text-xs cursor-pointer"
              :class="imageMode === 'off' ? 'border-[#EF4444] bg-rose-50 text-rose-700' : 'border-[#E2E8F0] text-gray-500'"
            >
              Off (0 Tokens)
            </button>
          </div>
        </div>

        <div>
          <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
            Max Images Per Unit ({{ maxImagesPerUnit }})
          </label>
          <input
            v-model.number="maxImagesPerUnit"
            type="range"
            min="0"
            max="3"
            :disabled="!isAdmin || imageMode === 'off'"
            class="w-full accent-[#10B981]"
          />
          <div class="flex justify-between text-[11px] font-bold text-gray-400">
            <span>0</span><span>1</span><span>2 (recommended)</span><span>3</span>
          </div>
        </div>
      </div>

      <!-- Image Storage Provider (Local vs Cloudflare R2) -->
      <div class="pt-4 border-t-2 border-gray-100 space-y-4">
        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div class="font-display text-lg font-bold flex items-center gap-2">
            <Cloud class="w-5 h-5 text-orange-500 shrink-0" />
            Generated Image Storage
          </div>
          <div class="flex gap-2">
            <button
              type="button"
              :disabled="!isAdmin"
              @click="storageProvider = 'local'"
              class="px-3 py-1.5 rounded-xl border-2 text-xs font-extrabold flex items-center gap-1.5 cursor-pointer"
              :class="storageProvider === 'local' ? 'border-[#10B981] bg-green-50 text-[#059669]' : 'border-[#E2E8F0] text-gray-500'"
            >
              <HardDrive class="w-3.5 h-3.5" />
              Local Disk
            </button>
            <button
              type="button"
              :disabled="!isAdmin"
              @click="storageProvider = 'r2'"
              class="px-3 py-1.5 rounded-xl border-2 text-xs font-extrabold flex items-center gap-1.5 cursor-pointer"
              :class="storageProvider === 'r2' ? 'border-orange-500 bg-orange-50 text-orange-700' : 'border-[#E2E8F0] text-gray-500'"
            >
              <Cloud class="w-3.5 h-3.5" />
              Cloudflare R2
            </button>
          </div>
        </div>

        <div v-if="storageProvider === 'r2'" class="grid grid-cols-1 sm:grid-cols-2 gap-3 p-4 rounded-2xl bg-orange-50/50 border-2 border-orange-200">
          <div>
            <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">R2 Account ID</label>
            <input
              v-model="r2AccountId"
              :disabled="!isAdmin"
              type="text"
              placeholder="e.g. 8a1b2c3d..."
              class="w-full px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-orange-400"
            />
          </div>
          <div>
            <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">Bucket Name</label>
            <input
              v-model="r2BucketName"
              :disabled="!isAdmin"
              type="text"
              placeholder="brainsprout-images"
              class="w-full px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-orange-400"
            />
          </div>
          <div>
            <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
              Access Key ID
              <span v-if="settingsStore.settings?.r2_access_key_id_hint" class="text-orange-700">
                ({{ settingsStore.settings.r2_access_key_id_hint }})
              </span>
            </label>
            <input
              v-model="r2AccessKeyId"
              :disabled="!isAdmin"
              type="password"
              placeholder="Leave blank to keep saved"
              class="w-full px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-orange-400"
            />
          </div>
          <div>
            <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
              Secret Access Key
              <span v-if="settingsStore.settings?.r2_secret_access_key_hint" class="text-orange-700">
                ({{ settingsStore.settings.r2_secret_access_key_hint }})
              </span>
            </label>
            <input
              v-model="r2SecretAccessKey"
              :disabled="!isAdmin"
              type="password"
              placeholder="Leave blank to keep saved"
              class="w-full px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-orange-400"
            />
          </div>
          <div class="sm:col-span-2 flex flex-col sm:flex-row gap-2 items-end">
            <div class="flex-1 w-full">
              <label class="block text-xs font-extrabold uppercase text-gray-500 mb-1">
                Public Base URL (Optional — leave empty to proxy private bucket through backend)
              </label>
              <input
                v-model="r2PublicBaseUrl"
                :disabled="!isAdmin"
                type="url"
                placeholder="https://pub-xxx.r2.dev"
                class="w-full px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-orange-400"
              />
            </div>
            <button
              v-if="isAdmin"
              type="button"
              :disabled="testingR2"
              @click="runR2Test"
              class="btn-3d btn-white px-4 py-2 text-xs shrink-0"
            >
              {{ testingR2 ? 'Testing R2...' : 'Test R2 Connection' }}
            </button>
          </div>
        </div>
      </div>

      <div v-if="isAdmin" class="flex justify-end">
        <button :disabled="savingAi" @click="saveAiAndStorageSettings" class="btn-3d btn-blue px-6 py-3 text-xs">
          {{ savingAi ? 'Saving...' : 'Save Global AI & Storage Settings' }}
        </button>
      </div>
    </section>

    <!-- Model Manager -->
    <section class="card-chunky p-4 sm:p-6 space-y-5">
      <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div>
          <div class="flex items-center gap-2 font-display text-xl font-bold">
            <Sparkles class="w-5 h-5 text-[#8B5CF6]" />
            Gemini Model Manager
          </div>
          <p class="text-xs font-bold text-gray-500">
            Add, edit, or discover new text & image models without redeploying BrainSprout.
          </p>
        </div>

        <button
          v-if="isAdmin"
          type="button"
          :disabled="discovering"
          @click="fetchLiveModels"
          class="btn-3d btn-purple px-4 py-2 text-xs shrink-0"
        >
          <Search class="w-3.5 h-3.5" />
          {{ discovering ? 'Fetching...' : 'Discover from Gemini API' }}
        </button>
      </div>

      <!-- Discovered models drawer -->
      <div v-if="discovered.length > 0" class="p-4 rounded-2xl bg-purple-50 border border-purple-200 space-y-2 max-h-60 overflow-y-auto">
        <div class="flex items-center justify-between">
          <span class="text-xs font-extrabold uppercase text-purple-800">
            Available Gemini API Models ({{ discovered.length }})
          </span>
          <button @click="discovered = []" class="text-xs font-bold text-purple-600 cursor-pointer">Close</button>
        </div>
        <div
          v-for="d in discovered"
          :key="d.model_id"
          class="flex items-center justify-between gap-3 p-2.5 rounded-xl bg-white border border-purple-100 text-xs"
        >
          <div class="min-w-0">
            <div class="font-extrabold truncate">{{ d.display_name }} <code class="text-purple-700">{{ d.model_id }}</code></div>
            <div class="text-gray-500 truncate">{{ d.suggested_type }} • {{ d.description }}</div>
          </div>
          <button
            v-if="!d.already_registered"
            @click="quickRegisterDiscovered(d)"
            class="btn-3d btn-green px-3 py-1 text-[11px] shrink-0"
          >
            Add
          </button>
          <span v-else class="text-[11px] font-extrabold text-gray-400 shrink-0">Added</span>
        </div>
      </div>

      <!-- Add Custom Model Form -->
      <form v-if="isAdmin" @submit.prevent="createModel" class="grid grid-cols-1 sm:grid-cols-12 gap-2.5 p-4 rounded-2xl bg-gray-50 border border-gray-200">
        <input
          v-model="newModelId"
          type="text"
          placeholder="Model ID (e.g. gemini-nano-banana-2.1)"
          required
          class="sm:col-span-4 px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-[#8B5CF6]"
        />
        <input
          v-model="newDisplayName"
          type="text"
          placeholder="Display Name"
          required
          class="sm:col-span-3 px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-[#8B5CF6]"
        />
        <select
          v-model="newModelType"
          class="sm:col-span-2 px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs"
        >
          <option value="text">Text</option>
          <option value="image">Image</option>
        </select>
        <input
          v-model="newModelNotes"
          type="text"
          placeholder="Notes"
          class="sm:col-span-2 px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none"
        />
        <button type="submit" class="sm:col-span-1 btn-3d btn-green py-2 text-xs">
          <Plus class="w-4 h-4" />
        </button>
      </form>

      <!-- Registered Models List -->
      <div class="space-y-2">
        <div
          v-for="m in settingsStore.models"
          :key="m.id"
          class="p-3.5 rounded-2xl border-2 border-gray-100 flex flex-col sm:flex-row sm:items-center justify-between gap-3"
        >
          <div class="space-y-0.5 flex-1">
            <div class="flex items-center gap-2 flex-wrap">
              <span
                class="text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full"
                :class="m.model_type === 'image' ? 'bg-amber-100 text-amber-800' : 'bg-sky-100 text-sky-800'"
              >
                {{ m.model_type }}
              </span>
              <input
                v-if="editingId === m.id"
                v-model="editDisplayName"
                class="px-2 py-1 rounded border text-xs font-bold"
              />
              <span v-else class="font-extrabold text-sm">{{ m.display_name }}</span>
              <code class="text-xs px-2 py-0.5 rounded bg-gray-100 text-gray-700 break-all">{{ m.model_id }}</code>
            </div>
            <input
              v-if="editingId === m.id"
              v-model="editNotes"
              class="w-full px-2 py-1 rounded border text-xs mt-1"
            />
            <p v-else class="text-xs font-semibold text-gray-500">{{ m.notes }}</p>
          </div>

          <div v-if="isAdmin" class="flex items-center gap-1.5 shrink-0">
            <template v-if="editingId === m.id">
              <button @click="saveEdit(m.id)" class="p-2 rounded-xl bg-green-50 text-[#059669] cursor-pointer">
                <Check class="w-4 h-4" />
              </button>
              <button @click="editingId = null" class="p-2 rounded-xl bg-gray-100 text-gray-500 cursor-pointer">
                <X class="w-4 h-4" />
              </button>
            </template>
            <template v-else>
              <button @click="startEdit(m)" class="p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer">
                <Pencil class="w-4 h-4" />
              </button>
              <button @click="removeModel(m.id)" class="p-2 rounded-xl hover:bg-rose-50 text-gray-400 hover:text-rose-600 cursor-pointer">
                <Trash2 class="w-4 h-4" />
              </button>
            </template>
          </div>
        </div>
      </div>
    </section>

    <!-- Admin 3D Landmark Models (.glb/.gltf) -->
    <section v-if="isAdmin" class="card-chunky p-6 space-y-5">
      <div class="flex items-center justify-between gap-3">
        <div>
          <div class="flex items-center gap-2 font-display text-xl font-bold">
            <Box class="w-5 h-5 text-[#10B981]" />
            3D Archipelago Landmark Models (.glb / .gltf)
          </div>
          <p class="text-xs font-semibold text-gray-500 mt-0.5">
            Upload custom 3D `.glb` or `.gltf` landmarks that learners can build on their islands using Wood & Stone.
          </p>
        </div>
      </div>

      <form @submit.prevent="handleUpload3dModel" class="p-4 rounded-2xl bg-[#F8FAFC] border-2 border-[#E2E8F0] space-y-3">
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <input
            v-model="model3dForm.name"
            type="text"
            placeholder="Model Name (e.g. Crystal Pagoda) *"
            required
            class="px-3 py-2 rounded-xl border-2 border-white bg-white font-bold text-xs outline-none focus:border-[#10B981]"
          />
          <input
            v-model="model3dForm.description"
            type="text"
            placeholder="Short description"
            class="px-3 py-2 rounded-xl border-2 border-white bg-white font-semibold text-xs outline-none focus:border-[#10B981]"
          />
        </div>
        <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
          <div>
            <label class="block text-[10px] font-extrabold uppercase text-gray-500 mb-1">Wood Cost</label>
            <input v-model.number="model3dForm.wood_cost" type="number" min="0" class="w-full px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
          </div>
          <div>
            <label class="block text-[10px] font-extrabold uppercase text-gray-500 mb-1">Stone Cost</label>
            <input v-model.number="model3dForm.stone_cost" type="number" min="0" class="w-full px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
          </div>
          <div>
            <label class="block text-[10px] font-extrabold uppercase text-gray-500 mb-1">Scale</label>
            <input v-model.number="model3dForm.scale" type="number" step="0.1" min="0.1" class="w-full px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
          </div>
          <div>
            <label class="block text-[10px] font-extrabold uppercase text-gray-500 mb-1">Y Offset</label>
            <input v-model.number="model3dForm.y_offset" type="number" step="0.1" class="w-full px-3 py-1.5 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
          </div>
        </div>
        <div class="flex flex-wrap items-center justify-between gap-3">
          <label class="btn-3d btn-white px-3.5 py-2 text-xs cursor-pointer">
            <Upload class="w-3.5 h-3.5" />
            {{ model3dFile ? model3dFile.name : 'Choose .glb / .gltf File (≤ 20 MB)' }}
            <input type="file" accept=".glb,.gltf" @change="onPick3dFile" class="hidden" />
          </label>
          <button
            type="submit"
            :disabled="!model3dFile || !model3dForm.name.trim() || uploading3dModel"
            class="btn-3d btn-green px-5 py-2 text-xs"
          >
            {{ uploading3dModel ? 'Uploading...' : 'Upload 3D Model' }}
          </button>
        </div>
      </form>

      <div v-if="loading3dModels" class="text-xs font-bold text-gray-400">Loading 3D models...</div>
      <div v-else-if="custom3dModels.length === 0" class="text-xs font-bold text-gray-400">
        No custom 3D models uploaded yet. Built-in cottages, lighthouses, and scenery are ready to use!
      </div>
      <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div
          v-for="m in custom3dModels"
          :key="m.id"
          class="p-3.5 rounded-2xl border-2 border-[#E2E8F0] space-y-3 bg-white"
        >
          <AssetPreview3D
            building-type="gazebo"
            :custom-model-url="m.model_url"
            :custom-model-scale="m.scale"
            :custom-model-y-offset="m.y_offset"
            biome="meadow"
            :title="m.name"
          />
          <div class="flex items-start justify-between gap-2">
            <div class="min-w-0 flex-1 space-y-1">
              <div v-if="editing3dId === m.id" class="space-y-1.5">
                <input v-model="edit3dForm.name" class="w-full px-2 py-1 rounded border text-xs font-bold" />
                <div class="flex gap-2">
                  <input v-model.number="edit3dForm.wood_cost" type="number" class="w-20 px-2 py-1 rounded border text-xs font-bold" />
                  <input v-model.number="edit3dForm.stone_cost" type="number" class="w-20 px-2 py-1 rounded border text-xs font-bold" />
                </div>
              </div>
              <template v-else>
                <div class="font-display font-bold text-sm text-[#1E293B] truncate">{{ m.name }}</div>
                <div class="text-xs font-bold text-gray-500">
                  🪵 {{ m.wood_cost }} · 🪨 {{ m.stone_cost }}
                </div>
              </template>
            </div>
            <div class="flex items-center gap-1">
              <template v-if="editing3dId === m.id">
                <button @click="saveEdit3dModel(m.id)" class="p-1.5 rounded-xl bg-green-50 text-[#059669] cursor-pointer">
                  <Check class="w-4 h-4" />
                </button>
                <button @click="editing3dId = null" class="p-1.5 rounded-xl bg-gray-100 text-gray-500 cursor-pointer">
                  <X class="w-4 h-4" />
                </button>
              </template>
              <template v-else>
                <button @click="startEdit3dModel(m)" class="p-1.5 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer">
                  <Pencil class="w-4 h-4" />
                </button>
                <button @click="delete3dModel(m.id)" class="p-1.5 rounded-xl hover:bg-rose-50 text-gray-400 hover:text-rose-600 cursor-pointer">
                  <Trash2 class="w-4 h-4" />
                </button>
              </template>
            </div>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>
