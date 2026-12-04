<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import {
  Building2,
  Copy,
  Check,
  KeyRound,
  Link2,
  Plus,
  Trash2,
  UserPlus,
  Users,
  AlertCircle,
} from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type {
  AccountInvite,
  AccountRole,
  AccountRow,
  AdminUserSummary,
  AllowedGameMode,
  ParentStudentLink,
  StudentLibraryAccess,
} from '../types';

const auth = useAuthStore();
const audio = useAudioStore();

const account = ref<AccountRow | null>(null);
const members = ref<AdminUserSummary[]>([]);
const invites = ref<AccountInvite[]>([]);
const links = ref<ParentStudentLink[]>([]);
const loading = ref(true);
const savingSettings = ref(false);
const errorMsg = ref('');
const statusMsg = ref('');

const gameMode = ref<AllowedGameMode>('both');
const studentLibraryAccess = ref<StudentLibraryAccess>('account_and_public');

const newInviteRole = ref<AccountRole>('student');
const creatingInvite = ref(false);
const copiedInviteId = ref<string | null>(null);

const newMemberUsername = ref('');
const newMemberEmail = ref('');
const newMemberDisplayName = ref('');
const newMemberPassword = ref('');
const newMemberRole = ref<AccountRole>('student');
const creatingMember = ref(false);

const linkParentId = ref('');
const linkStudentId = ref('');
const creatingLink = ref(false);

const canInvite = computed(
  () => Boolean(auth.isPlatformAdmin || auth.user?.account_invites_enabled),
);
const parentsList = computed(() => members.value.filter((m) => m.role === 'parent'));
const studentsList = computed(() => members.value.filter((m) => m.role === 'student'));

async function loadAll() {
  loading.value = true;
  errorMsg.value = '';
  try {
    const [acct, mems, invs, lnks] = await Promise.all([
      apiRequest<AccountRow>('/account'),
      apiRequest<AdminUserSummary[]>('/account/members'),
      apiRequest<AccountInvite[]>('/account/invites'),
      apiRequest<ParentStudentLink[]>('/account/links'),
    ]);
    account.value = acct;
    gameMode.value = acct.allowed_game_mode;
    studentLibraryAccess.value = acct.student_library_access;
    members.value = mems;
    invites.value = invs;
    links.value = lnks;
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to load account settings';
  } finally {
    loading.value = false;
  }
}

onMounted(loadAll);

async function saveAccountSettings() {
  savingSettings.value = true;
  errorMsg.value = '';
  statusMsg.value = '';
  try {
    const updated = await apiRequest<AccountRow>('/account/settings', {
      method: 'PATCH',
      body: JSON.stringify({
        allowed_game_mode: gameMode.value,
        student_library_access: studentLibraryAccess.value,
      }),
    });
    account.value = updated;
    await auth.fetchMe();
    audio.sfx.playCorrect(1);
    statusMsg.value = 'Account mode and library settings saved!';
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to save account settings';
  } finally {
    savingSettings.value = false;
  }
}

async function createInvite() {
  if (!canInvite.value || creatingInvite.value) return;
  creatingInvite.value = true;
  errorMsg.value = '';
  try {
    const inv = await apiRequest<AccountInvite>('/account/invites', {
      method: 'POST',
      body: JSON.stringify({ role: newInviteRole.value }),
    });
    invites.value.unshift(inv);
    audio.sfx.playCorrect(1);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to create invite';
  } finally {
    creatingInvite.value = false;
  }
}

async function copyInviteLink(inv: AccountInvite) {
  const url = `${window.location.origin}/auth?invite=${inv.code}`;
  await navigator.clipboard.writeText(url);
  copiedInviteId.value = inv.id;
  audio.sfx.playSelect();
  setTimeout(() => {
    if (copiedInviteId.value === inv.id) copiedInviteId.value = null;
  }, 2000);
}

async function revokeInvite(id: string) {
  await apiRequest(`/account/invites/${id}`, { method: 'DELETE' });
  invites.value = invites.value.filter((i) => i.id !== id);
  audio.sfx.playClick();
}

async function createMember() {
  if (!canInvite.value || creatingMember.value) return;
  creatingMember.value = true;
  errorMsg.value = '';
  try {
    const created = await apiRequest<AdminUserSummary>('/account/members', {
      method: 'POST',
      body: JSON.stringify({
        username: newMemberUsername.value.trim(),
        email: newMemberEmail.value.trim(),
        display_name: newMemberDisplayName.value.trim() || undefined,
        password: newMemberPassword.value,
        role: newMemberRole.value,
      }),
    });
    members.value.unshift(created);
    newMemberUsername.value = '';
    newMemberEmail.value = '';
    newMemberDisplayName.value = '';
    newMemberPassword.value = '';
    audio.sfx.playCorrect(1);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to create member';
  } finally {
    creatingMember.value = false;
  }
}

async function updateMember(member: AdminUserSummary, patch: { role?: AccountRole; ai_approved?: boolean }) {
  try {
    const updated = await apiRequest<AdminUserSummary>(`/account/members/${member.id}`, {
      method: 'PATCH',
      body: JSON.stringify(patch),
    });
    const idx = members.value.findIndex((m) => m.id === member.id);
    if (idx !== -1) members.value[idx] = updated;
    audio.sfx.playClick();
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to update member';
  }
}

async function createParentLink() {
  if (!linkParentId.value || !linkStudentId.value || creatingLink.value) return;
  creatingLink.value = true;
  errorMsg.value = '';
  try {
    const link = await apiRequest<ParentStudentLink>('/account/links', {
      method: 'POST',
      body: JSON.stringify({
        parent_id: linkParentId.value,
        student_id: linkStudentId.value,
      }),
    });
    if (!links.value.some((l) => l.id === link.id)) {
      links.value.unshift(link);
    }
    audio.sfx.playCorrect(1);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to link parent and student';
  } finally {
    creatingLink.value = false;
  }
}

async function deleteParentLink(id: string) {
  await apiRequest(`/account/links/${id}`, { method: 'DELETE' });
  links.value = links.value.filter((l) => l.id !== id);
  audio.sfx.playClick();
}
</script>

<template>
  <section class="card-chunky p-6 space-y-6">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-2xl bg-emerald-100 text-[#059669] flex items-center justify-center">
          <Building2 class="w-5 h-5" />
        </div>
        <div>
          <h2 class="font-display text-xl font-bold text-[#1E293B]">
            Account Administration — {{ account?.name || auth.user?.account_name }}
          </h2>
          <p class="text-xs font-bold text-gray-500">
            Configure Quest Path / Island Mode, student library visibility, invites, and members.
          </p>
        </div>
      </div>
    </div>

    <div
      v-if="auth.user && !auth.isPlatformAdmin && (!auth.user.account_ai_enabled || !auth.user.account_invites_enabled)"
      class="flex items-start gap-2.5 p-3.5 rounded-2xl bg-amber-50 border-2 border-amber-200 text-amber-900 text-xs font-bold"
    >
      <AlertCircle class="w-4 h-4 shrink-0 mt-0.5 text-amber-600" />
      <span>
        Your account is awaiting Super-Admin approval. Once approved, AI lesson generation, Sprout AI chat, and member invites will be enabled.
      </span>
    </div>

    <div v-if="errorMsg" class="p-3 rounded-2xl bg-rose-50 border border-rose-200 text-rose-700 text-xs font-bold">
      {{ errorMsg }}
    </div>
    <div v-if="statusMsg" class="p-3 rounded-2xl bg-emerald-50 border border-emerald-200 text-emerald-700 text-xs font-bold">
      {{ statusMsg }}
    </div>

    <!-- Learning Mode & Student Library Access -->
    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div class="p-4 rounded-2xl bg-slate-50 border border-slate-200 space-y-2.5">
        <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500">
          Enabled Learning Modes
        </label>
        <select
          v-model="gameMode"
          class="w-full px-3.5 py-2.5 rounded-xl border-2 border-[#E2E8F0] bg-white font-bold text-sm outline-none focus:border-[#10B981]"
        >
          <option value="both">Both (Quest Path & 3D Island Mode)</option>
          <option value="quest_path">Quest Path Only</option>
          <option value="island_mode">3D Island Mode Only</option>
        </select>
      </div>

      <div class="p-4 rounded-2xl bg-slate-50 border border-slate-200 space-y-2.5">
        <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500">
          Student Library Access
        </label>
        <select
          v-model="studentLibraryAccess"
          class="w-full px-3.5 py-2.5 rounded-xl border-2 border-[#E2E8F0] bg-white font-bold text-sm outline-none focus:border-[#10B981]"
        >
          <option value="account_and_public">Account-Wide & Public Library</option>
          <option value="account_only">Account-Wide Library Only</option>
          <option value="disabled">Disabled for Students (Assigned Only)</option>
        </select>
      </div>
    </div>

    <div class="flex justify-end">
      <button
        type="button"
        :disabled="savingSettings"
        @click="saveAccountSettings"
        class="btn-3d btn-green px-5 py-2.5 text-xs"
      >
        {{ savingSettings ? 'Saving...' : 'Save Account Settings' }}
      </button>
    </div>

    <!-- Invites Section -->
    <div class="pt-4 border-t border-slate-200 space-y-3">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h3 class="font-display text-lg font-bold text-[#1E293B] flex items-center gap-2">
          <KeyRound class="w-4 h-4 text-[#0EA5E9]" />
          Invite Codes & Registration Links
        </h3>
        <div class="flex items-center gap-2">
          <select
            v-model="newInviteRole"
            :disabled="!canInvite"
            class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white font-bold text-xs outline-none"
          >
            <option value="student">Student</option>
            <option value="teacher">Teacher</option>
            <option value="parent">Parent</option>
            <option value="admin">Account Admin</option>
          </select>
          <button
            type="button"
            :disabled="!canInvite || creatingInvite"
            @click="createInvite"
            class="btn-3d btn-blue px-3.5 py-1.5 text-xs disabled:opacity-50"
          >
            <Plus class="w-3.5 h-3.5" />
            Create Invite
          </button>
        </div>
      </div>

      <div v-if="invites.length === 0" class="text-xs font-bold text-gray-400">
        No invite codes created yet.
      </div>
      <div v-else class="space-y-2">
        <div
          v-for="inv in invites"
          :key="inv.id"
          class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-2xl bg-slate-50 border border-slate-200"
        >
          <div class="flex items-center gap-2.5">
            <code class="px-2.5 py-1 rounded-lg bg-white border border-slate-200 font-extrabold text-xs text-[#1E293B]">
              {{ inv.code }}
            </code>
            <span class="text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-sky-100 text-sky-800">
              {{ inv.role }}
            </span>
            <span class="text-xs font-bold text-gray-400">
              Used {{ inv.uses_count }}{{ inv.max_uses ? `/${inv.max_uses}` : '' }}
            </span>
          </div>
          <div class="flex items-center gap-2">
            <button
              type="button"
              @click="copyInviteLink(inv)"
              class="btn-3d btn-white px-3 py-1 text-xs"
            >
              <Check v-if="copiedInviteId === inv.id" class="w-3.5 h-3.5 text-emerald-600" />
              <Copy v-else class="w-3.5 h-3.5" />
              {{ copiedInviteId === inv.id ? 'Copied Link' : 'Copy Link' }}
            </button>
            <button
              type="button"
              @click="revokeInvite(inv.id)"
              class="p-1.5 rounded-xl text-gray-400 hover:text-rose-600 hover:bg-rose-50 cursor-pointer"
              title="Revoke invite"
            >
              <Trash2 class="w-4 h-4" />
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- Direct Member Creation & List -->
    <div class="pt-4 border-t border-slate-200 space-y-4">
      <h3 class="font-display text-lg font-bold text-[#1E293B] flex items-center gap-2">
        <Users class="w-4 h-4 text-[#10B981]" />
        Account Members ({{ members.length }})
      </h3>

      <form
        v-if="canInvite"
        @submit.prevent="createMember"
        class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-6 gap-2 p-3.5 rounded-2xl bg-slate-50 border border-slate-200"
      >
        <input v-model="newMemberUsername" required placeholder="Username" class="px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
        <input v-model="newMemberEmail" type="email" required placeholder="Email" class="px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
        <input v-model="newMemberDisplayName" placeholder="Display name" class="px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
        <input v-model="newMemberPassword" type="password" required placeholder="Password (6+)" class="px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold" />
        <select v-model="newMemberRole" class="px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-bold">
          <option value="student">Student</option>
          <option value="teacher">Teacher</option>
          <option value="parent">Parent</option>
          <option value="admin">Admin</option>
        </select>
        <button type="submit" :disabled="creatingMember" class="btn-3d btn-green px-3 py-2 text-xs">
          <UserPlus class="w-3.5 h-3.5" />
          Add Member
        </button>
      </form>

      <div class="space-y-2 max-h-64 overflow-y-auto">
        <div
          v-for="m in members"
          :key="m.id"
          class="flex flex-wrap items-center justify-between gap-2 p-3 rounded-2xl bg-slate-50 border border-slate-200"
        >
          <div>
            <div class="font-extrabold text-sm text-[#1E293B]">
              {{ m.display_name }} <span class="text-xs text-gray-400">@{{ m.username }}</span>
            </div>
            <div class="text-xs font-bold text-gray-400">{{ m.email }}</div>
          </div>
          <div class="flex items-center gap-2">
            <select
              :value="m.role"
              @change="updateMember(m, { role: ($event.target as HTMLSelectElement).value as AccountRole })"
              class="px-2.5 py-1 rounded-xl border border-[#E2E8F0] bg-white text-xs font-extrabold capitalize"
            >
              <option value="admin">Admin</option>
              <option value="teacher">Teacher</option>
              <option value="parent">Parent</option>
              <option value="student">Student</option>
            </select>
            <button
              v-if="!m.is_admin"
              type="button"
              @click="updateMember(m, { ai_approved: !m.ai_approved })"
              class="px-2.5 py-1 rounded-xl text-xs font-extrabold cursor-pointer"
              :class="m.ai_approved ? 'bg-emerald-100 text-emerald-800' : 'bg-gray-200 text-gray-600'"
            >
              {{ m.ai_approved ? 'AI On' : 'AI Off' }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- Parent-Student Links -->
    <div class="pt-4 border-t border-slate-200 space-y-3">
      <h3 class="font-display text-lg font-bold text-[#1E293B] flex items-center gap-2">
        <Link2 class="w-4 h-4 text-[#8B5CF6]" />
        Parent – Child Links
      </h3>
      <div class="flex flex-wrap items-center gap-2">
        <select v-model="linkParentId" class="px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold">
          <option value="">Select Parent...</option>
          <option v-for="p in parentsList" :key="p.id" :value="p.id">
            {{ p.display_name }} (@{{ p.username }})
          </option>
        </select>
        <select v-model="linkStudentId" class="px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold">
          <option value="">Select Student...</option>
          <option v-for="s in studentsList" :key="s.id" :value="s.id">
            {{ s.display_name }} (@{{ s.username }})
          </option>
        </select>
        <button
          type="button"
          :disabled="!linkParentId || !linkStudentId || creatingLink"
          @click="createParentLink"
          class="btn-3d btn-blue px-4 py-2 text-xs disabled:opacity-50"
        >
          Link Parent & Student
        </button>
      </div>

      <div v-if="links.length > 0" class="space-y-1.5">
        <div
          v-for="l in links"
          :key="l.id"
          class="flex items-center justify-between p-2.5 rounded-xl bg-purple-50/60 border border-purple-200 text-xs font-bold"
        >
          <span>
            Parent <strong>{{ l.parent_display_name }}</strong> (@{{ l.parent_username }}) → Student <strong>{{ l.student_display_name }}</strong> (@{{ l.student_username }})
          </span>
          <button
            type="button"
            @click="deleteParentLink(l.id)"
            class="p-1 rounded-lg text-gray-400 hover:text-rose-600 cursor-pointer"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>
    </div>
  </section>
</template>
