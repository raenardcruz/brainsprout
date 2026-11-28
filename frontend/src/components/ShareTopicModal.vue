<script setup lang="ts">
import { ref, watch } from 'vue';
import { X, Link2, Copy, Check, UserPlus, Trash2, RefreshCw, Globe } from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import type { TopicShareEntry, TopicSharesResponse } from '../types';
import { useAudioStore } from '../stores/audio';
import { useTopicsStore } from '../stores/topics';

const props = defineProps<{
  open: boolean;
  topicId: string;
  topicTitle: string;
  isPublic?: boolean;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'published', isPublic: boolean): void;
}>();

const audio = useAudioStore();
const topicsStore = useTopicsStore();
const tab = ref<'user' | 'link' | 'public'>('user');
const shares = ref<TopicSharesResponse | null>(null);
const publicState = ref(false);
const publishing = ref(false);
const identifier = ref('');
const loading = ref(false);
const errorMsg = ref('');
const copied = ref(false);

async function loadShares() {
  if (!props.topicId) return;
  loading.value = true;
  errorMsg.value = '';
  try {
    shares.value = await apiRequest<TopicSharesResponse>(`/topics/${props.topicId}/shares`);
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
      publicState.value = Boolean(props.isPublic);
      loadShares();
    }
  },
);

async function togglePublic(next: boolean) {
  if (!props.topicId || publishing.value) return;
  publishing.value = true;
  errorMsg.value = '';
  try {
    const res = await topicsStore.publishTopic(props.topicId, next);
    publicState.value = res.is_public;
    audio.sfx.playCorrect(1);
    emit('published', res.is_public);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to update public library status';
  } finally {
    publishing.value = false;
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

      <div class="grid grid-cols-3 gap-1.5 p-1 rounded-2xl bg-gray-100">
        <button
          @click="tab = 'user'"
          class="py-2 rounded-xl text-xs sm:text-sm font-extrabold cursor-pointer"
          :class="tab === 'user' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
        >
          Direct User
        </button>
        <button
          @click="tab = 'link'"
          class="py-2 rounded-xl text-xs sm:text-sm font-extrabold cursor-pointer"
          :class="tab === 'link' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
        >
          Share Link
        </button>
        <button
          @click="tab = 'public'"
          class="py-2 rounded-xl text-xs sm:text-sm font-extrabold cursor-pointer"
          :class="tab === 'public' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
        >
          Public Library
        </button>
      </div>

      <div
        v-if="errorMsg"
        class="p-3 rounded-2xl bg-rose-50 border border-rose-200 text-rose-700 text-xs font-bold"
      >
        {{ errorMsg }}
      </div>

      <div v-if="tab === 'user'" class="space-y-4">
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

      <div v-else-if="tab === 'public'" class="space-y-4">
        <div class="flex items-center justify-between gap-3 p-4 rounded-2xl bg-emerald-50/70 border border-emerald-200">
          <div class="flex items-start gap-2.5">
            <Globe class="w-5 h-5 text-[#10B981] shrink-0 mt-0.5" />
            <div>
              <div class="font-extrabold text-sm text-[#1E293B]">Publish to Public Library</div>
              <div class="text-xs font-semibold text-gray-600">
                Anyone on BrainSprout can discover this topic by tag or search and add it to their account.
              </div>
            </div>
          </div>
          <button
            :disabled="publishing"
            @click="togglePublic(!publicState)"
            class="px-4 py-2 rounded-xl font-extrabold text-xs cursor-pointer shrink-0 disabled:opacity-50"
            :class="
              publicState
                ? 'bg-[#10B981] text-white'
                : 'bg-gray-200 text-gray-600'
            "
          >
            {{ publicState ? 'PUBLISHED' : 'PRIVATE' }}
          </button>
        </div>

        <p v-if="publicState" class="text-xs font-bold text-emerald-700 text-center">
          This topic is live in the Public Library! Learners can add it with one click.
        </p>
      </div>
    </div>
  </div>
</template>
