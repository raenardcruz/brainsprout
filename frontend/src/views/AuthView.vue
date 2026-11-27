<script setup lang="ts">
import { ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { AlertCircle, Info, Sprout } from 'lucide-vue-next';
import SproutMascot from '../components/SproutMascot.vue';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';

const route = useRoute();
const router = useRouter();
const auth = useAuthStore();
const audio = useAudioStore();

const mode = ref<'login' | 'register'>('login');
const identifier = ref('');
const username = ref('');
const email = ref('');
const displayName = ref('');
const password = ref('');
const loading = ref(false);
const errorMsg = ref('');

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

      <div class="card-chunky p-6 space-y-5">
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
          class="flex items-start gap-2 p-3 rounded-2xl bg-sky-50 border-2 border-sky-200 text-sky-800 text-xs font-bold"
        >
          <Info class="w-4 h-4 shrink-0 mt-0.5 text-[#0EA5E9]" />
          <span>
            New accounts can immediately play topics shared with them. Creating new topics and using Sprout AI chat require admin approval.
          </span>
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
