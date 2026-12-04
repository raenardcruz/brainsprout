<script setup lang="ts">
import { onMounted, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { AlertCircle, Building2, CheckCircle2, Info, KeyRound, Sprout } from 'lucide-vue-next';
import SproutMascot from '../components/SproutMascot.vue';
import { apiRequest } from '../api/client';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type { InvitePreview } from '../types';

const route = useRoute();
const router = useRouter();
const auth = useAuthStore();
const audio = useAudioStore();

const mode = ref<'login' | 'register'>('login');
const registerMode = ref<'create_account' | 'join_account'>('create_account');
const identifier = ref('');
const username = ref('');
const email = ref('');
const displayName = ref('');
const accountName = ref('');
const inviteCode = ref('');
const invitePreview = ref<InvitePreview | null>(null);
const inviteError = ref('');
const password = ref('');
const loading = ref(false);
const errorMsg = ref('');

let previewTimer: ReturnType<typeof setTimeout> | null = null;

async function fetchInvitePreview(code: string) {
  const clean = code.trim().toUpperCase();
  if (clean.length < 4) {
    invitePreview.value = null;
    inviteError.value = '';
    return;
  }
  try {
    invitePreview.value = await apiRequest<InvitePreview>(`/auth/invites/${encodeURIComponent(clean)}`);
    inviteError.value = invitePreview.value.valid ? '' : invitePreview.value.reason || 'Invite is not valid';
  } catch (err) {
    invitePreview.value = null;
    inviteError.value = err instanceof Error ? err.message : 'Invite code not found';
  }
}

watch(inviteCode, (val) => {
  if (previewTimer) clearTimeout(previewTimer);
  previewTimer = setTimeout(() => fetchInvitePreview(val), 350);
});

onMounted(() => {
  const inv = typeof route.query.invite === 'string' ? route.query.invite.trim() : '';
  if (inv) {
    mode.value = 'register';
    registerMode.value = 'join_account';
    inviteCode.value = inv.toUpperCase();
    fetchInvitePreview(inv);
  }
});

async function acceptInviteLoggedIn() {
  if (!inviteCode.value.trim() || loading.value) return;
  loading.value = true;
  errorMsg.value = '';
  try {
    await auth.joinInvite(inviteCode.value.trim().toUpperCase());
    audio.sfx.playCorrect(2);
    router.push('/');
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to join account';
  } finally {
    loading.value = false;
  }
}

async function submit() {
  audio.sfx.playClick();
  loading.value = true;
  errorMsg.value = '';
  try {
    if (mode.value === 'login') {
      await auth.login(identifier.value.trim(), password.value);
    } else {
      await auth.register(
        username.value.trim(),
        email.value.trim(),
        displayName.value.trim() || username.value.trim(),
        password.value,
        {
          mode: registerMode.value,
          account_name: registerMode.value === 'create_account' ? accountName.value.trim() : undefined,
          invite_code: registerMode.value === 'join_account' ? inviteCode.value.trim().toUpperCase() : undefined,
        },
      );
    }
    audio.sfx.playCorrect(2);
    const redirect = (route.query.redirect as string) || '/';
    router.push(redirect);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Authentication failed';
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div class="min-h-screen flex items-center justify-center p-4 bg-gradient-to-b from-[#F5F8F6] to-[#EBF5E0]">
    <div class="w-full max-w-md space-y-6">
      <div class="text-center space-y-2">
        <div class="flex justify-center">
          <SproutMascot mood="excited" :size="96" />
        </div>
        <div class="inline-flex items-center gap-2">
          <Sprout class="w-7 h-7 text-[#10B981]" />
          <h1 class="font-display text-4xl font-bold text-[#059669]">BrainSprout</h1>
        </div>
        <p class="text-sm font-bold text-gray-500">
          Turn any subject into a playful, high-retention learning quest
        </p>
      </div>

      <div v-if="auth.user && inviteCode" class="card-chunky p-6 space-y-4">
        <h2 class="font-display text-xl font-bold text-[#1E293B]">Join Another Account</h2>
        <p class="text-xs font-bold text-gray-500">
          Signed in as <strong>{{ auth.user.email }}</strong>. Accept this invite to add the account to your switcher.
        </p>
        <div
          v-if="invitePreview && invitePreview.valid"
          class="flex items-center gap-2 p-3 rounded-xl bg-emerald-50 border border-emerald-200 text-emerald-800 text-xs font-bold"
        >
          <CheckCircle2 class="w-4 h-4 shrink-0 text-emerald-600" />
          <span>
            Joining <strong>{{ invitePreview.account_name }}</strong> as <strong class="uppercase">{{ invitePreview.role }}</strong>
          </span>
        </div>
        <div v-else-if="inviteError" class="text-xs font-bold text-rose-600">{{ inviteError }}</div>
        <div v-if="errorMsg" class="text-xs font-bold text-rose-600">{{ errorMsg }}</div>
        <div class="flex gap-2">
          <button
            type="button"
            :disabled="loading || Boolean(inviteError)"
            @click="acceptInviteLoggedIn"
            class="btn-3d btn-green flex-1 py-3 text-sm disabled:opacity-50"
          >
            {{ loading ? 'Joining...' : 'Accept Invite & Switch' }}
          </button>
          <button type="button" @click="router.push('/')" class="btn-3d btn-white px-4 py-3 text-sm">
            Cancel
          </button>
        </div>
      </div>

      <div v-else class="card-chunky p-6 space-y-5">
        <div class="grid grid-cols-2 gap-2 p-1 rounded-2xl bg-gray-100">
          <button
            type="button"
            @click="mode = 'login'; errorMsg = ''; audio.sfx.playSelect()"
            class="py-2.5 rounded-xl font-extrabold text-sm cursor-pointer"
            :class="mode === 'login' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
          >
            Sign In
          </button>
          <button
            type="button"
            @click="mode = 'register'; errorMsg = ''; audio.sfx.playSelect()"
            class="py-2.5 rounded-xl font-extrabold text-sm cursor-pointer"
            :class="mode === 'register' ? 'bg-white shadow-xs text-[#1E293B]' : 'text-gray-500'"
          >
            Create Account
          </button>
        </div>

        <div
          v-if="errorMsg"
          class="flex items-start gap-2 p-3 rounded-2xl bg-rose-50 border-2 border-rose-200 text-rose-700 text-xs font-bold"
        >
          <AlertCircle class="w-4 h-4 shrink-0 mt-0.5" />
          <span>{{ errorMsg }}</span>
        </div>

        <div
          v-if="mode === 'register'"
          class="space-y-3"
        >
          <div class="grid grid-cols-2 gap-2 p-1 rounded-xl bg-emerald-50 border border-emerald-200">
            <button
              type="button"
              @click="registerMode = 'create_account'; errorMsg = ''; audio.sfx.playSelect()"
              class="py-2 px-2 rounded-lg font-extrabold text-xs inline-flex items-center justify-center gap-1.5 cursor-pointer"
              :class="registerMode === 'create_account' ? 'bg-white shadow-xs text-[#059669]' : 'text-gray-600'"
            >
              <Building2 class="w-3.5 h-3.5" />
              New Account
            </button>
            <button
              type="button"
              @click="registerMode = 'join_account'; errorMsg = ''; audio.sfx.playSelect()"
              class="py-2 px-2 rounded-lg font-extrabold text-xs inline-flex items-center justify-center gap-1.5 cursor-pointer"
              :class="registerMode === 'join_account' ? 'bg-white shadow-xs text-[#059669]' : 'text-gray-600'"
            >
              <KeyRound class="w-3.5 h-3.5" />
              Join via Invite
            </button>
          </div>

          <div
            v-if="registerMode === 'create_account'"
            class="flex items-start gap-2 p-3 rounded-2xl bg-sky-50 border-2 border-sky-200 text-sky-800 text-xs font-bold"
          >
            <Info class="w-4 h-4 shrink-0 mt-0.5 text-[#0EA5E9]" />
            <span>
              You'll become the Account Admin. New accounts require Super-Admin approval before AI generation and member invites are enabled. You can also reuse an existing email with its password to add another account.
            </span>
          </div>
          <div
            v-else
            class="flex items-start gap-2 p-3 rounded-2xl bg-sky-50 border-2 border-sky-200 text-sky-800 text-xs font-bold"
          >
            <Info class="w-4 h-4 shrink-0 mt-0.5 text-[#0EA5E9]" />
            <span>
              Enter the invite code from your Account Admin to join as a Teacher, Parent, Student, or Admin.
            </span>
          </div>
        </div>

        <form @submit.prevent="submit" class="space-y-3.5">
          <template v-if="mode === 'login'">
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Username or Email
              </label>
              <input
                v-model="identifier"
                type="text"
                required
                placeholder="admin or you@example.com"
                class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold"
              />
            </div>
          </template>

          <template v-else>
            <div v-if="registerMode === 'create_account'">
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Account / Organization Name
              </label>
              <input
                v-model="accountName"
                type="text"
                required
                placeholder="Oakridge School or Smith Family"
                class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold"
              />
            </div>

            <div v-else class="space-y-2">
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Invite Code
              </label>
              <input
                v-model="inviteCode"
                type="text"
                required
                placeholder="ABCD1234"
                class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold uppercase tracking-wider"
              />
              <div
                v-if="invitePreview && invitePreview.valid"
                class="flex items-center gap-2 p-2.5 rounded-xl bg-emerald-50 border border-emerald-200 text-emerald-800 text-xs font-bold"
              >
                <CheckCircle2 class="w-4 h-4 shrink-0 text-emerald-600" />
                <span>
                  Joining <strong>{{ invitePreview.account_name }}</strong> as <strong class="uppercase">{{ invitePreview.role }}</strong>
                </span>
              </div>
              <div
                v-else-if="inviteError"
                class="text-xs font-bold text-rose-600 px-1"
              >
                {{ inviteError }}
              </div>
            </div>

            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Username
              </label>
              <input
                v-model="username"
                type="text"
                required
                placeholder="alex_learns"
                class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold"
              />
            </div>
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Email
              </label>
              <input
                v-model="email"
                type="email"
                required
                placeholder="alex@example.com"
                class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold"
              />
            </div>
            <div>
              <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
                Display Name
              </label>
              <input
                v-model="displayName"
                type="text"
                placeholder="Alex"
                class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold"
              />
            </div>
          </template>

          <div>
            <label class="block text-xs font-extrabold uppercase tracking-wide text-gray-500 mb-1">
              Password
            </label>
            <input
              v-model="password"
              type="password"
              required
              :minlength="mode === 'register' ? 6 : undefined"
              placeholder="••••••"
              class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold"
            />
          </div>

          <button
            type="submit"
            :disabled="loading"
            class="btn-3d btn-green w-full py-3.5 text-base mt-2"
          >
            {{ loading ? 'Please wait...' : mode === 'login' ? 'Start Learning' : 'Create Free Account' }}
          </button>
        </form>
      </div>
    </div>
  </div>
</template>
