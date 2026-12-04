<script setup lang="ts">
import { ref, watch } from 'vue';
import { X, Link2, Copy, Check, UserPlus, Trash2, RefreshCw, Globe, Building2, Lock, GraduationCap } from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import type { StudentSummary, TopicShareEntry, TopicSharesResponse, TopicVisibility } from '../types';
import { useAudioStore } from '../stores/audio';
import { useTopicsStore } from '../stores/topics';

const props = defineProps<{
  open: boolean;
  topicId: string;
  topicTitle: string;
  isPublic?: boolean;
  visibility?: TopicVisibility;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'published', isPublic: boolean): void;
}>();

const audio = useAudioStore();
const topicsStore = useTopicsStore();
const tab = ref<'assign' | 'user' | 'link' | 'public'>('assign');
const shares = ref<TopicSharesResponse | null>(null);
const visibilityState = ref<TopicVisibility>('private');
const publishing = ref(false);
const identifier = ref('');
const loading = ref(false);
const errorMsg = ref('');
const copied = ref(false);

const students = ref<StudentSummary[]>([]);
const selectedStudentIds = ref<string[]>([]);
const assigning = ref(false);
const assignSuccessMsg = ref('');

async function loadShares() {
  if (!props.topicId) return;
  loading.value = true;
  errorMsg.value = '';
  try {
    const [sharesRes, studentsRes] = await Promise.all([
      apiRequest<TopicSharesResponse>(`/topics/${props.topicId}/shares`),
      apiRequest<StudentSummary[]>('/account/students').catch(() => [] as StudentSummary[]),
    ]);
    shares.value = sharesRes;
    students.value = studentsRes;
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to load sharing settings';
  } finally {
    loading.value = false;
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      identifier.value = '';
      selectedStudentIds.value = [];
      assignSuccessMsg.value = '';
      visibilityState.value = props.visibility ?? (props.isPublic ? 'public' : 'private');
      loadShares();
    }
  },
);

async function setVisibility(next: TopicVisibility) {
  if (!props.topicId || publishing.value) return;
  publishing.value = true;
  errorMsg.value = '';
  try {
    const res = await topicsStore.publishTopic(props.topicId, next);
    visibilityState.value = res.visibility;
    audio.sfx.playCorrect(1);
    emit('published', res.is_public);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to update visibility';
  } finally {
    publishing.value = false;
  }
}

function toggleStudent(id: string) {
  const idx = selectedStudentIds.value.indexOf(id);
  if (idx === -1) selectedStudentIds.value.push(id);
  else selectedStudentIds.value.splice(idx, 1);
}

async function assignSelected() {
  if (!props.topicId || selectedStudentIds.value.length === 0 || assigning.value) return;
  assigning.value = true;
  errorMsg.value = '';
  assignSuccessMsg.value = '';
  try {
    const res = await apiRequest<{ assigned_count: number }>(`/topics/${props.topicId}/assign`, {
      method: 'POST',
      body: JSON.stringify({ student_ids: selectedStudentIds.value }),
    });
    audio.sfx.playCorrect(2);
    assignSuccessMsg.value = `Assigned to ${res.assigned_count} student${res.assigned_count === 1 ? '' : 's'}!`;
    selectedStudentIds.value = [];
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to assign lesson';
  } finally {
    assigning.value = false;
  }
}

async function shareWithUser() {
  if (!identifier.value.trim()) return;
  errorMsg.value = '';
  try {
    const entry = await apiRequest<TopicShareEntry>(`/topics/${props.topicId}/shares`, {
      method: 'POST',
      body: JSON.stringify({ identifier: identifier.value.trim() }),
    });
    audio.sfx.playCorrect(1);
    identifier.value = '';
    if (shares.value) {
      const idx = shares.value.direct_shares.findIndex((s) => s.id === entry.id);
      if (idx === -1) shares.value.direct_shares.unshift(entry);
    }
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Could not share topic';
  }
}

async function revokeShare(shareId: string) {
  await apiRequest(`/topics/${props.topicId}/shares/${shareId}`, { method: 'DELETE' });
  if (shares.value) {
    shares.value.direct_shares = shares.value.direct_shares.filter((s) => s.id !== shareId);
  }
}

async function updateLink(enabled: boolean, regenerate = false) {
  const res = await apiRequest<{ share_code: string; share_link_enabled: boolean }>(
    `/topics/${props.topicId}/share-link`,
    {
      method: 'POST',
      body: JSON.stringify({ enabled, regenerate }),
    },
  );
  if (shares.value) {
    shares.value.share_code = res.share_code;
    shares.value.share_link_enabled = res.share_link_enabled;
  }
  audio.sfx.playClick();
}

function shareUrl(): string {
  if (!shares.value) return '';
  return `${window.location.origin}/share/${shares.value.share_code}`;
}

async function copyLink() {
  await navigator.clipboard.writeText(shareUrl());
  copied.value = true;
  audio.sfx.playSelect();
  setTimeout(() => (copied.value = false), 2000);
}
</script>

<template>
  <div v-if="open" class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
    <div class="card-chunky w-full max-w-md max-h-[90dvh] overflow-y-auto p-5 sm:p-6 relative space-y-5">
      <button
        @click="emit('close')"
        class="absolute top-4 right-4 p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer"
      >
        <X class="w-5 h-5" />
      </button>

      <div>
        <h2 class="font-display text-2xl font-bold">Share Learning Path</h2>
        <p class="text-sm text-gray-500 font-semibold truncate">{{ topicTitle }}</p>
        <p class="text-xs text-gray-400 font-bold mt-1">
          Recipients get their own independent progress, XP, and mistake reviews!
        </p>
      </div>

      <div class="grid grid-cols-4 gap-1 p-1 rounded-2xl bg-gray-100">
        <button
          @click="tab = 'assign'"
          class="py-2 rounded-xl text-xs font-extrabold cursor-pointer"
          :class="tab === 'assign' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
        >
          Assign
        </button>
        <button
          @click="tab = 'user'"
          class="py-2 rounded-xl text-xs font-extrabold cursor-pointer"
          :class="tab === 'user' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
        >
          Direct User
        </button>
        <button
          @click="tab = 'link'"
          class="py-2 rounded-xl text-xs font-extrabold cursor-pointer"
          :class="tab === 'link' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
        >
          Share Link
        </button>
        <button
          @click="tab = 'public'"
          class="py-2 rounded-xl text-xs font-extrabold cursor-pointer"
          :class="tab === 'public' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
        >
          Publish
        </button>
      </div>

      <div
        v-if="errorMsg"
        class="p-3 rounded-2xl bg-rose-50 border border-rose-200 text-rose-700 text-xs font-bold"
      >
        {{ errorMsg }}
      </div>

      <div v-if="tab === 'assign'" class="space-y-4">
        <div
          v-if="assignSuccessMsg"
          class="p-3 rounded-2xl bg-emerald-50 border border-emerald-200 text-emerald-700 text-xs font-bold"
        >
          {{ assignSuccessMsg }}
        </div>

        <div v-if="students.length === 0" class="p-4 rounded-2xl bg-gray-50 border border-gray-200 text-center text-xs font-bold text-gray-500">
          No students available to assign in your account yet. Invite or link students in Settings.
        </div>

        <template v-else>
          <div class="space-y-2 max-h-52 overflow-y-auto">
            <label
              v-for="st in students"
              :key="st.id"
              class="flex items-center justify-between p-3 rounded-2xl border-2 cursor-pointer transition-colors"
              :class="selectedStudentIds.includes(st.id) ? 'border-[#10B981] bg-emerald-50/50' : 'border-[#E2E8F0] hover:bg-gray-50'"
            >
              <div class="flex items-center gap-2.5 min-w-0">
                <input
                  type="checkbox"
                  :checked="selectedStudentIds.includes(st.id)"
                  @change="toggleStudent(st.id)"
                  class="w-4 h-4 accent-[#10B981]"
                />
                <div class="min-w-0">
                  <div class="font-extrabold text-sm text-[#1E293B] truncate">{{ st.display_name }}</div>
                  <div class="text-xs font-bold text-gray-400 truncate">@{{ st.username }}</div>
                </div>
              </div>
              <span class="text-xs font-extrabold text-sky-600 shrink-0">{{ st.total_xp }} XP</span>
            </label>
          </div>

          <button
            type="button"
            :disabled="assigning || selectedStudentIds.length === 0"
            @click="assignSelected"
            class="btn-3d btn-green w-full py-2.5 text-sm disabled:opacity-50"
          >
            <GraduationCap class="w-4 h-4" />
            {{ assigning ? 'Assigning...' : `Assign to ${selectedStudentIds.length} Student${selectedStudentIds.length === 1 ? '' : 's'}` }}
          </button>
        </template>
      </div>

      <div v-else-if="tab === 'user'" class="space-y-4">
        <form @submit.prevent="shareWithUser" class="flex gap-2">
          <input
            v-model="identifier"
            type="text"
            placeholder="Username or email"
            class="flex-1 min-w-0 px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#0EA5E9] outline-none font-bold text-sm"
          />
          <button type="submit" class="btn-3d btn-blue px-4 py-2.5 text-xs shrink-0">
            <UserPlus class="w-4 h-4" />
            Send
          </button>
        </form>

        <div v-if="shares && shares.direct_shares.length > 0" class="space-y-2 max-h-48 overflow-y-auto">
          <div
            v-for="s in shares.direct_shares"
            :key="s.id"
            class="flex items-center justify-between p-3 rounded-2xl bg-gray-50 border border-gray-200"
          >
            <div>
              <div class="font-extrabold text-sm">@{{ s.shared_with_username }}</div>
              <div class="text-xs font-bold text-gray-400 capitalize">
                {{ s.shared_with_display_name }} • {{ s.status }}
              </div>
            </div>
            <button
              @click="revokeShare(s.id)"
              class="p-1.5 rounded-xl text-gray-400 hover:text-rose-600 hover:bg-rose-50 cursor-pointer"
              title="Revoke"
            >
              <Trash2 class="w-4 h-4" />
            </button>
          </div>
        </div>
        <p v-else class="text-xs font-bold text-gray-400 text-center py-3">
          Not shared directly with anyone yet.
        </p>
      </div>

      <div v-else-if="tab === 'link' && shares" class="space-y-4">
        <div class="flex items-center justify-between p-4 rounded-2xl bg-gray-50 border border-gray-200">
          <div>
            <div class="font-extrabold text-sm">Enable Shareable Link</div>
            <div class="text-xs font-semibold text-gray-500">
              Any signed-in user with this link can enroll
            </div>
          </div>
          <button
            @click="updateLink(!shares.share_link_enabled)"
            class="px-4 py-2 rounded-xl font-extrabold text-xs cursor-pointer"
            :class="
              shares.share_link_enabled
                ? 'bg-[#10B981] text-white'
                : 'bg-gray-200 text-gray-600'
            "
          >
            {{ shares.share_link_enabled ? 'ON' : 'OFF' }}
          </button>
        </div>

        <div v-if="shares.share_link_enabled" class="space-y-3">
          <div class="flex items-center gap-2 p-2.5 rounded-2xl bg-sky-50 border-2 border-sky-200">
            <Link2 class="w-4 h-4 text-sky-600 shrink-0" />
            <input
              :value="shareUrl()"
              readonly
              class="flex-1 min-w-0 bg-transparent text-xs font-bold text-sky-900 outline-none"
            />
            <button @click="copyLink" class="btn-3d btn-blue px-3 py-1.5 text-xs shrink-0">
              <Check v-if="copied" class="w-3.5 h-3.5" />
              <Copy v-else class="w-3.5 h-3.5" />
              {{ copied ? 'Copied' : 'Copy' }}
            </button>
          </div>

          <div class="flex items-center justify-between text-xs font-bold text-gray-500">
            <span>Share Code: <code class="px-2 py-0.5 rounded bg-gray-100">{{ shares.share_code }}</code></span>
            <button
              @click="updateLink(true, true)"
              class="inline-flex items-center gap-1 text-sky-600 hover:underline cursor-pointer"
            >
              <RefreshCw class="w-3 h-3" />
              Reset Code
            </button>
          </div>
        </div>
      </div>

      <div v-else-if="tab === 'public'" class="space-y-3">
        <button
          type="button"
          :disabled="publishing"
          @click="setVisibility('private')"
          class="w-full text-left flex items-start gap-3 p-3.5 rounded-2xl border-2 cursor-pointer transition-colors"
          :class="visibilityState === 'private' ? 'border-[#1E293B] bg-slate-50' : 'border-[#E2E8F0] hover:bg-gray-50'"
        >
          <Lock class="w-5 h-5 text-slate-600 shrink-0 mt-0.5" />
          <div class="flex-1">
            <div class="font-extrabold text-sm text-[#1E293B]">Private</div>
            <div class="text-xs font-semibold text-gray-500">Only you and students/members you assign or share with.</div>
          </div>
          <span v-if="visibilityState === 'private'" class="text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-slate-200 text-slate-800">Active</span>
        </button>

        <button
          type="button"
          :disabled="publishing"
          @click="setVisibility('account')"
          class="w-full text-left flex items-start gap-3 p-3.5 rounded-2xl border-2 cursor-pointer transition-colors"
          :class="visibilityState === 'account' ? 'border-[#0EA5E9] bg-sky-50/70' : 'border-[#E2E8F0] hover:bg-gray-50'"
        >
          <Building2 class="w-5 h-5 text-[#0EA5E9] shrink-0 mt-0.5" />
          <div class="flex-1">
            <div class="font-extrabold text-sm text-[#1E293B]">Account-Wide Only</div>
            <div class="text-xs font-semibold text-gray-500">Visible in the Library only to members of your account.</div>
          </div>
          <span v-if="visibilityState === 'account'" class="text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-sky-200 text-sky-900">Active</span>
        </button>

        <button
          type="button"
          :disabled="publishing"
          @click="setVisibility('public')"
          class="w-full text-left flex items-start gap-3 p-3.5 rounded-2xl border-2 cursor-pointer transition-colors"
          :class="visibilityState === 'public' ? 'border-[#10B981] bg-emerald-50/70' : 'border-[#E2E8F0] hover:bg-gray-50'"
        >
          <Globe class="w-5 h-5 text-[#10B981] shrink-0 mt-0.5" />
          <div class="flex-1">
            <div class="font-extrabold text-sm text-[#1E293B]">Public Library</div>
            <div class="text-xs font-semibold text-gray-500">Discoverable across all accounts in the global Public Library.</div>
          </div>
          <span v-if="visibilityState === 'public'" class="text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-emerald-200 text-emerald-900">Active</span>
        </button>
      </div>
    </div>
  </div>
</template>
