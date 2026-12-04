<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { Shield, CheckCircle2, Trash2 } from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type { AdminAccountSummary, AllowedGameMode, StudentLibraryAccess } from '../types';

const auth = useAuthStore();
const audio = useAudioStore();

const accounts = ref<AdminAccountSummary[]>([]);
const loading = ref(true);
const errorMsg = ref('');

async function loadAccounts() {
  loading.value = true;
  errorMsg.value = '';
  try {
    accounts.value = await apiRequest<AdminAccountSummary[]>('/admin/accounts');
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to load accounts';
  } finally {
    loading.value = false;
  }
}

onMounted(loadAccounts);

async function patchAccount(
  acct: AdminAccountSummary,
  patch: Partial<{
    ai_enabled: boolean;
    invites_enabled: boolean;
    allowed_game_mode: AllowedGameMode;
    student_library_access: StudentLibraryAccess;
  }>,
) {
  errorMsg.value = '';
  try {
    const updated = await apiRequest<AdminAccountSummary>(`/admin/accounts/${acct.id}`, {
      method: 'PATCH',
      body: JSON.stringify(patch),
    });
    const idx = accounts.value.findIndex((a) => a.id === acct.id);
    if (idx !== -1) accounts.value[idx] = updated;
    if (acct.id === auth.user?.account_id) {
      await auth.fetchMe();
    }
    audio.sfx.playCorrect(1);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to update account';
  }
}

async function deleteAccount(acct: AdminAccountSummary) {
  if (!confirm(`Delete account "${acct.name}" and all its members/topics?`)) return;
  try {
    await apiRequest(`/admin/accounts/${acct.id}`, { method: 'DELETE' });
    accounts.value = accounts.value.filter((a) => a.id !== acct.id);
    audio.sfx.playClick();
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to delete account';
  }
}
</script>

<template>
  <section class="card-chunky p-6 space-y-5">
    <div class="flex items-center gap-3">
      <div class="w-10 h-10 rounded-2xl bg-purple-100 text-purple-700 flex items-center justify-center">
        <Shield class="w-5 h-5" />
      </div>
      <div>
        <h2 class="font-display text-xl font-bold text-[#1E293B]">
          Super-Admin: Manage All Accounts ({{ accounts.length }})
        </h2>
        <p class="text-xs font-bold text-gray-500">
          Approve newly registered accounts for AI & member invites, and configure Quest Path / Island Mode per account.
        </p>
      </div>
    </div>

    <div v-if="errorMsg" class="p-3 rounded-2xl bg-rose-50 border border-rose-200 text-rose-700 text-xs font-bold">
      {{ errorMsg }}
    </div>

    <div v-if="loading" class="text-xs font-bold text-gray-400">Loading accounts...</div>

    <div v-else class="space-y-3">
      <div
        v-for="acct in accounts"
        :key="acct.id"
        class="p-4 rounded-2xl border-2 space-y-3"
        :class="!acct.ai_enabled || !acct.invites_enabled ? 'border-amber-200 bg-amber-50/40' : 'border-[#E2E8F0] bg-slate-50/70'"
      >
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div>
            <div class="flex items-center gap-2">
              <span class="font-display text-base font-bold text-[#1E293B]">{{ acct.name }}</span>
              <span
                v-if="acct.ai_enabled && acct.invites_enabled"
                class="text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-emerald-100 text-emerald-800"
              >
                Active
              </span>
              <span
                v-else
                class="text-[10px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-amber-100 text-amber-800"
              >
                Pending Approval
              </span>
            </div>
            <div class="text-xs font-bold text-gray-500 mt-0.5">
              Admin: {{ acct.admin_username || '—' }} ({{ acct.admin_email || '—' }}) ·
              {{ acct.members_count }} members ({{ acct.students_count }} students) ·
              {{ acct.topics_count }} topics
            </div>
          </div>

          <div class="flex items-center gap-2">
            <button
              v-if="!acct.ai_enabled || !acct.invites_enabled"
              type="button"
              @click="patchAccount(acct, { ai_enabled: true, invites_enabled: true })"
              class="btn-3d btn-green px-3.5 py-1.5 text-xs"
            >
              <CheckCircle2 class="w-3.5 h-3.5" />
              Approve Account
            </button>
            <button
              v-if="acct.id !== auth.user?.account_id"
              type="button"
              @click="deleteAccount(acct)"
              class="p-1.5 rounded-xl text-gray-400 hover:text-rose-600 hover:bg-rose-50 cursor-pointer"
              title="Delete account"
            >
              <Trash2 class="w-4 h-4" />
            </button>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2 pt-2 border-t border-slate-200/70">
          <button
            type="button"
            @click="patchAccount(acct, { ai_enabled: !acct.ai_enabled })"
            class="px-3 py-2 rounded-xl border text-xs font-extrabold cursor-pointer"
            :class="acct.ai_enabled ? 'border-emerald-300 bg-emerald-50 text-emerald-800' : 'border-gray-200 bg-white text-gray-600'"
          >
            AI: {{ acct.ai_enabled ? 'Enabled' : 'Disabled' }}
          </button>

          <button
            type="button"
            @click="patchAccount(acct, { invites_enabled: !acct.invites_enabled })"
            class="px-3 py-2 rounded-xl border text-xs font-extrabold cursor-pointer"
            :class="acct.invites_enabled ? 'border-sky-300 bg-sky-50 text-sky-800' : 'border-gray-200 bg-white text-gray-600'"
          >
            Invites: {{ acct.invites_enabled ? 'Enabled' : 'Disabled' }}
          </button>

          <select
            :value="acct.allowed_game_mode"
            @change="patchAccount(acct, { allowed_game_mode: ($event.target as HTMLSelectElement).value as AllowedGameMode })"
            class="px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-extrabold"
          >
            <option value="both">Modes: Both</option>
            <option value="quest_path">Modes: Quest Path Only</option>
            <option value="island_mode">Modes: Island Mode Only</option>
          </select>

          <select
            :value="acct.student_library_access"
            @change="patchAccount(acct, { student_library_access: ($event.target as HTMLSelectElement).value as StudentLibraryAccess })"
            class="px-3 py-2 rounded-xl border border-[#E2E8F0] bg-white text-xs font-extrabold"
          >
            <option value="account_and_public">Student Lib: Account + Public</option>
            <option value="account_only">Student Lib: Account Only</option>
            <option value="disabled">Student Lib: Disabled</option>
          </select>
        </div>
      </div>
    </div>
  </section>
</template>
