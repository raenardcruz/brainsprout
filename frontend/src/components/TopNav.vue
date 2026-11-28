<script setup lang="ts">
import { useRouter } from 'vue-router';
import { Flame, Gem, Heart, Volume2, VolumeX, Settings, LogOut, Sprout, Compass } from 'lucide-vue-next';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';

const router = useRouter();
const auth = useAuthStore();
const audio = useAudioStore();

async function handleLogout() {
  audio.sfx.playClick();
  await auth.logout();
  router.push('/auth');
}
</script>

<template>
  <header class="sticky top-0 z-30 bg-white/95 backdrop-blur border-b-2 border-[#E2E8F0]">
    <div class="max-w-6xl mx-auto px-3 sm:px-4 h-14 sm:h-16 flex items-center justify-between gap-2 sm:gap-4">
      <RouterLink
        to="/"
        @click="audio.sfx.playClick()"
        class="flex items-center gap-2 sm:gap-2.5 group min-w-0 shrink-0"
      >
        <div class="w-9 h-9 sm:w-10 sm:h-10 rounded-xl sm:rounded-2xl bg-[#10B981] border-b-4 border-[#059669] flex items-center justify-center text-white shadow-sm group-hover:scale-105 transition-transform shrink-0">
          <Sprout class="w-5 h-5 sm:w-6 sm:h-6" />
        </div>
        <div class="hidden min-[420px]:flex items-center">
          <span class="font-display text-lg sm:text-xl font-bold tracking-tight text-[#059669]">
            BrainSprout
          </span>
          <span
            v-if="auth.user?.is_admin"
            class="hidden md:inline-block ml-2 text-[10px] font-extrabold uppercase tracking-wider px-2 py-0.5 rounded-full bg-purple-100 text-purple-700"
          >
            Admin
          </span>
          <span
            v-else-if="auth.user && !auth.canUseAi"
            title="You can play shared topics. Generating new topics and Sprout AI chat unlock after admin approval."
            class="hidden md:inline-block ml-2 text-[10px] font-extrabold uppercase tracking-wider px-2 py-0.5 rounded-full bg-amber-100 text-amber-800"
          >
            Pending Approval
          </span>
        </div>
      </RouterLink>

      <div v-if="auth.user" class="flex items-center gap-1.5 sm:gap-3">
        <RouterLink
          to="/library"
          @click="audio.sfx.playClick()"
          class="px-2.5 sm:px-3 py-1 sm:py-1.5 inline-flex items-center gap-1.5 rounded-xl border-2 border-[#E2E8F0] hover:border-[#10B981] hover:bg-emerald-50 text-xs sm:text-sm font-extrabold text-gray-700 hover:text-[#059669] transition-colors shrink-0"
          title="Public Library"
        >
          <Compass class="w-4 h-4 text-[#10B981]" />
          <span class="hidden sm:inline">Library</span>
        </RouterLink>

        <div
          class="flex items-center gap-1 sm:gap-1.5 px-2 sm:px-3 py-1 sm:py-1.5 rounded-xl bg-orange-50 border border-orange-200 font-extrabold text-orange-600 text-xs sm:text-sm"
          title="Daily Streak"
        >
          <Flame class="w-3.5 h-3.5 sm:w-4 sm:h-4 fill-orange-500 text-orange-500 shrink-0" />
          <span>{{ auth.user.current_streak }}</span>
        </div>

        <div
          class="flex items-center gap-1 sm:gap-1.5 px-2 sm:px-3 py-1 sm:py-1.5 rounded-xl bg-sky-50 border border-sky-200 font-extrabold text-sky-600 text-xs sm:text-sm"
          title="Total XP"
        >
          <Gem class="w-3.5 h-3.5 sm:w-4 sm:h-4 fill-sky-500 text-sky-500 shrink-0" />
          <span>{{ auth.user.total_xp }}</span>
        </div>

        <div
          class="flex items-center gap-1 sm:gap-1.5 px-2 sm:px-3 py-1 sm:py-1.5 rounded-xl bg-rose-50 border border-rose-200 font-extrabold text-rose-600 text-xs sm:text-sm"
          title="Hearts"
        >
          <Heart class="w-3.5 h-3.5 sm:w-4 sm:h-4 fill-rose-500 text-rose-500 shrink-0" />
          <span>{{ auth.user.hearts }}</span>
        </div>

        <button
          @click="audio.toggleMute()"
          class="p-1.5 sm:p-2 rounded-xl border-2 border-[#E2E8F0] hover:bg-gray-100 text-gray-600 cursor-pointer shrink-0"
          :title="audio.enabled ? 'Mute SFX' : 'Unmute SFX'"
        >
          <Volume2 v-if="audio.enabled" class="w-4 h-4 text-[#10B981]" />
          <VolumeX v-else class="w-4 h-4 text-gray-400" />
        </button>

        <RouterLink
          to="/settings"
          @click="audio.sfx.playClick()"
          class="p-1.5 sm:p-2 rounded-xl border-2 border-[#E2E8F0] hover:bg-gray-100 text-gray-600 shrink-0"
          title="Settings"
        >
          <Settings class="w-4 h-4" />
        </RouterLink>

        <button
          @click="handleLogout"
          class="p-1.5 sm:px-3 sm:py-1.5 inline-flex items-center gap-1.5 rounded-xl border-2 border-[#E2E8F0] hover:bg-rose-50 hover:border-rose-200 hover:text-rose-600 text-sm font-bold text-gray-600 cursor-pointer shrink-0"
          title="Log out"
        >
          <LogOut class="w-4 h-4" />
          <span class="hidden sm:inline max-w-[90px] truncate">{{ auth.user.username }}</span>
        </button>
      </div>
    </div>
  </header>
</template>
