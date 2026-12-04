<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import {
  Flame,
  Gem,
  Heart,
  Volume2,
  VolumeX,
  Music,
  SkipForward,
  Settings,
  LogOut,
  Sprout,
  Compass,
  Map as MapIcon,
  Mountain,
  Menu,
  X,
  GraduationCap,
  Building2,
} from 'lucide-vue-next';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import { useTopicsStore } from '../stores/topics';

const route = useRoute();
const router = useRouter();
const auth = useAuthStore();
const audio = useAudioStore();
const topicsStore = useTopicsStore();

const mobileMenuOpen = ref(false);
const switchingAccount = ref(false);

async function onSwitchAccount(accountId: string) {
  if (!accountId || accountId === auth.user?.account_id || switchingAccount.value) return;
  switchingAccount.value = true;
  try {
    await auth.switchAccount(accountId);
    audio.sfx.playCorrect(1);
    await topicsStore.fetchHomeData();
    if (route.path !== '/') {
      router.push('/');
    }
  } catch {
    audio.sfx.playWrong();
  } finally {
    switchingAccount.value = false;
  }
}

const isIslandMode = computed(
  () => route.path.startsWith('/archipelago') || route.path.endsWith('/island'),
);

watch(
  () => route.fullPath,
  () => {
    mobileMenuOpen.value = false;
  },
);

async function handleLogout() {
  audio.sfx.playClick();
  mobileMenuOpen.value = false;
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
            Super Admin
          </span>
          <span
            v-else-if="auth.user"
            class="hidden md:inline-block ml-2 text-[10px] font-extrabold uppercase tracking-wider px-2 py-0.5 rounded-full bg-emerald-100 text-emerald-800"
            :title="auth.user.account_name"
          >
            {{ auth.user.role }}
          </span>
          <span
            v-if="auth.user && !auth.user.is_admin && !auth.user.account_ai_enabled"
            title="This account is pending Super-Admin approval for AI generation, Sprout AI, and member invites."
            class="hidden lg:inline-block ml-1.5 text-[10px] font-extrabold uppercase tracking-wider px-2 py-0.5 rounded-full bg-amber-100 text-amber-800"
          >
            Pending Approval
          </span>
        </div>
      </RouterLink>

      <div v-if="auth.user" class="flex items-center gap-1 sm:gap-3">
        <!-- Account Selector (when user belongs to multiple accounts) -->
        <div
          v-if="auth.user.accounts && auth.user.accounts.length > 1"
          class="hidden sm:inline-flex items-center gap-1.5 px-2.5 py-1 rounded-xl border-2 border-[#E2E8F0] bg-[#F8FAFC] shrink-0"
          title="Switch active account"
        >
          <Building2 class="w-3.5 h-3.5 text-[#059669] shrink-0" />
          <select
            :value="auth.user.account_id"
            :disabled="switchingAccount"
            @change="onSwitchAccount(($event.target as HTMLSelectElement).value)"
            class="bg-transparent text-xs font-extrabold text-[#1E293B] outline-none cursor-pointer max-w-[140px] truncate"
          >
            <option
              v-for="acct in auth.user.accounts"
              :key="acct.account_id"
              :value="acct.account_id"
            >
              {{ acct.account_name }} ({{ acct.role }})
            </option>
          </select>
        </div>

        <!-- Mode Switcher: Quest Path <-> 3D Archipelago (only when both modes are enabled for this account) -->
        <div
          v-if="auth.canUseQuestPath && auth.canUseIslandMode"
          class="hidden md:inline-flex items-center p-0.5 rounded-xl border-2 border-[#E2E8F0] bg-[#F8FAFC] shrink-0"
        >
          <RouterLink
            to="/"
            @click="audio.sfx.playClick()"
            class="px-2.5 py-1 rounded-lg text-xs font-extrabold inline-flex items-center gap-1 transition-colors"
            :class="!isIslandMode ? 'bg-white text-[#059669] shadow-xs' : 'text-gray-500 hover:text-gray-800'"
            title="2D Winding Quest Path"
          >
            <MapIcon class="w-3.5 h-3.5" />
            <span>Quest Path</span>
          </RouterLink>
          <RouterLink
            to="/archipelago"
            @click="audio.sfx.playSail()"
            class="px-2.5 py-1 rounded-lg text-xs font-extrabold inline-flex items-center gap-1 transition-colors"
            :class="isIslandMode ? 'bg-white text-[#0284C7] shadow-xs' : 'text-gray-500 hover:text-gray-800'"
            title="3D Learning Archipelago"
          >
            <Mountain class="w-3.5 h-3.5" />
            <span>3D Archipelago</span>
          </RouterLink>
        </div>

        <RouterLink
          v-if="auth.canUseQuestPath && auth.canUseIslandMode"
          :to="isIslandMode ? '/' : '/archipelago'"
          @click="isIslandMode ? audio.sfx.playClick() : audio.sfx.playSail()"
          class="md:hidden p-1.5 rounded-xl border-2 border-[#E2E8F0] hover:border-sky-400 hover:bg-sky-50 text-sky-600 shrink-0"
          :title="isIslandMode ? 'Switch to Quest Path' : '3D Archipelago'"
        >
          <MapIcon v-if="isIslandMode" class="w-4 h-4 text-[#10B981]" />
          <Mountain v-else class="w-4 h-4" />
        </RouterLink>

        <RouterLink
          v-if="auth.canViewLibrary"
          to="/library"
          @click="audio.sfx.playClick()"
          class="hidden sm:inline-flex px-3 py-1.5 items-center gap-1.5 rounded-xl border-2 border-[#E2E8F0] hover:border-[#10B981] hover:bg-emerald-50 text-sm font-extrabold text-gray-700 hover:text-[#059669] transition-colors shrink-0"
          title="Library"
        >
          <Compass class="w-4 h-4 text-[#10B981]" />
          <span>Library</span>
        </RouterLink>

        <RouterLink
          v-if="auth.canViewCopilot"
          to="/copilot"
          @click="audio.sfx.playClick()"
          class="hidden sm:inline-flex px-3 py-1.5 items-center gap-1.5 rounded-xl border-2 border-[#E2E8F0] hover:border-[#8B5CF6] hover:bg-purple-50 text-sm font-extrabold text-gray-700 hover:text-purple-700 transition-colors shrink-0"
          title="Parent & Teacher Co-Pilot Insights"
        >
          <GraduationCap class="w-4 h-4 text-[#8B5CF6]" />
          <span>Co-Pilot</span>
        </RouterLink>

        <div
          class="flex items-center gap-1 sm:gap-1.5 px-1.5 sm:px-3 py-1 sm:py-1.5 rounded-xl bg-orange-50 border border-orange-200 font-extrabold text-orange-600 text-xs sm:text-sm"
          :title="`Streak: ${auth.user.current_streak}d · Weekly Goal: ${auth.user.weekly_active_days}/${auth.user.weekly_streak_goal} days · ${auth.user.streak_freezes_remaining} Auto-Freeze(s)`"
        >
          <Flame class="w-3.5 h-3.5 sm:w-4 sm:h-4 fill-orange-500 text-orange-500 shrink-0" />
          <span>{{ auth.user.weekly_active_days }}/{{ auth.user.weekly_streak_goal }}</span>
        </div>

        <div
          class="flex items-center gap-1 sm:gap-1.5 px-1.5 sm:px-3 py-1 sm:py-1.5 rounded-xl bg-sky-50 border border-sky-200 font-extrabold text-sky-600 text-xs sm:text-sm"
          title="Total XP"
        >
          <Gem class="w-3.5 h-3.5 sm:w-4 sm:h-4 fill-sky-500 text-sky-500 shrink-0" />
          <span>{{ auth.user.total_xp }}</span>
        </div>

        <RouterLink
          v-if="auth.user.practice_mode !== 'challenge'"
          to="/settings"
          @click="audio.sfx.playClick()"
          class="flex items-center gap-1 sm:gap-1.5 px-1.5 sm:px-3 py-1 sm:py-1.5 rounded-xl bg-emerald-50 border border-emerald-200 font-extrabold text-[#059669] text-xs sm:text-sm"
          title="Cozy Mode active (unlimited gentle retries). Click to configure in Settings."
        >
          <Sprout class="w-3.5 h-3.5 sm:w-4 sm:h-4 shrink-0" />
          <span class="hidden md:inline">Cozy</span>
        </RouterLink>
        <div
          v-else
          class="flex items-center gap-1 sm:gap-1.5 px-1.5 sm:px-3 py-1 sm:py-1.5 rounded-xl bg-rose-50 border border-rose-200 font-extrabold text-rose-600 text-xs sm:text-sm"
          title="Challenge Mode Hearts"
        >
          <Heart class="w-3.5 h-3.5 sm:w-4 sm:h-4 fill-rose-500 text-rose-500 shrink-0" />
          <span>{{ auth.user.hearts }}</span>
        </div>

        <!-- Desktop secondary controls -->
        <div class="hidden sm:flex items-center gap-2 sm:gap-3">
          <button
            @click="audio.toggleMute()"
            class="p-2 rounded-xl border-2 border-[#E2E8F0] hover:bg-gray-100 text-gray-600 cursor-pointer shrink-0"
            :title="audio.enabled ? 'Mute SFX' : 'Unmute SFX'"
          >
            <Volume2 v-if="audio.enabled" class="w-4 h-4 text-[#10B981]" />
            <VolumeX v-else class="w-4 h-4 text-gray-400" />
          </button>

          <button
            @click="audio.toggleBgm()"
            class="p-2 rounded-xl border-2 border-[#E2E8F0] hover:bg-gray-100 cursor-pointer shrink-0"
            :class="audio.bgmEnabled ? 'text-[#0EA5E9]' : 'text-gray-400'"
            :title="audio.bgmEnabled ? 'Mute Island BGM' : 'Enable Island BGM'"
          >
            <Music class="w-4 h-4" />
          </button>

          <button
            v-if="audio.bgmEnabled && audio.bgmTracks.length > 1"
            @click="audio.nextBgmTrack()"
            class="p-2 rounded-xl border-2 border-[#E2E8F0] hover:bg-gray-100 text-[#0EA5E9] cursor-pointer shrink-0"
            :title="`Next track (${audio.currentBgmTrack?.title ?? 'BGM'})`"
          >
            <SkipForward class="w-4 h-4" />
          </button>

          <RouterLink
            to="/settings"
            @click="audio.sfx.playClick()"
            class="p-2 rounded-xl border-2 border-[#E2E8F0] hover:bg-gray-100 text-gray-600 shrink-0"
            title="Settings"
          >
            <Settings class="w-4 h-4" />
          </RouterLink>

          <button
            @click="handleLogout"
            class="px-3 py-1.5 inline-flex items-center gap-1.5 rounded-xl border-2 border-[#E2E8F0] hover:bg-rose-50 hover:border-rose-200 hover:text-rose-600 text-sm font-bold text-gray-600 cursor-pointer shrink-0"
            title="Log out"
          >
            <LogOut class="w-4 h-4" />
            <span class="max-w-[90px] truncate">{{ auth.user.username }}</span>
          </button>
        </div>

        <!-- Mobile expandable menu button -->
        <div class="relative sm:hidden">
          <button
            type="button"
            @click="mobileMenuOpen = !mobileMenuOpen; audio.sfx.playClick()"
            class="p-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white hover:bg-gray-50 text-gray-700 cursor-pointer shrink-0"
            :aria-expanded="mobileMenuOpen"
            aria-label="More navigation and settings"
          >
            <X v-if="mobileMenuOpen" class="w-4 h-4" />
            <Menu v-else class="w-4 h-4" />
          </button>

          <div
            v-if="mobileMenuOpen"
            class="fixed inset-0 z-40"
            @click="mobileMenuOpen = false"
          ></div>

          <div
            v-if="mobileMenuOpen"
            class="absolute right-0 top-[calc(100%+8px)] w-56 rounded-2xl bg-white border-2 border-[#E2E8F0] shadow-xl p-2 z-50 flex flex-col gap-1"
          >
            <div class="px-2.5 py-1.5 border-b border-slate-100 flex items-center justify-between gap-2">
              <span class="text-xs font-extrabold text-[#1E293B] truncate">{{ auth.user.username }}</span>
              <span
                v-if="auth.user.is_admin"
                class="text-[10px] font-extrabold uppercase tracking-wider px-1.5 py-0.5 rounded-full bg-purple-100 text-purple-700 shrink-0"
              >
                Admin
              </span>
              <span
                v-else-if="!auth.canUseAi"
                class="text-[10px] font-extrabold uppercase tracking-wider px-1.5 py-0.5 rounded-full bg-amber-100 text-amber-800 shrink-0"
              >
                Pending
              </span>
            </div>

            <div
              v-if="auth.user.accounts && auth.user.accounts.length > 1"
              class="px-2 py-1.5 border-b border-slate-100"
            >
              <label class="block text-[10px] font-extrabold uppercase text-gray-400 mb-1">Active Account</label>
              <select
                :value="auth.user.account_id"
                :disabled="switchingAccount"
                @change="onSwitchAccount(($event.target as HTMLSelectElement).value); mobileMenuOpen = false"
                class="w-full px-2 py-1.5 rounded-lg border border-[#E2E8F0] bg-slate-50 text-xs font-extrabold text-[#1E293B]"
              >
                <option
                  v-for="acct in auth.user.accounts"
                  :key="acct.account_id"
                  :value="acct.account_id"
                >
                  {{ acct.account_name }} ({{ acct.role }})
                </option>
              </select>
            </div>

            <RouterLink
              v-if="auth.canViewLibrary"
              to="/library"
              @click="audio.sfx.playClick(); mobileMenuOpen = false"
              class="flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-emerald-50 hover:text-[#059669]"
            >
              <Compass class="w-4 h-4 text-[#10B981]" />
              <span>Library</span>
            </RouterLink>

            <RouterLink
              v-if="auth.canViewCopilot"
              to="/copilot"
              @click="audio.sfx.playClick(); mobileMenuOpen = false"
              class="flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-purple-50 hover:text-purple-700"
            >
              <GraduationCap class="w-4 h-4 text-[#8B5CF6]" />
              <span>Co-Pilot Insights</span>
            </RouterLink>

            <button
              type="button"
              @click="audio.toggleMute()"
              class="flex items-center justify-between px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50 cursor-pointer"
            >
              <span class="flex items-center gap-2.5">
                <Volume2 v-if="audio.enabled" class="w-4 h-4 text-[#10B981]" />
                <VolumeX v-else class="w-4 h-4 text-gray-400" />
                <span>Sound Effects</span>
              </span>
              <span class="text-[11px] font-bold" :class="audio.enabled ? 'text-[#059669]' : 'text-gray-400'">
                {{ audio.enabled ? 'On' : 'Off' }}
              </span>
            </button>

            <button
              type="button"
              @click="audio.toggleBgm()"
              class="flex items-center justify-between px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50 cursor-pointer"
            >
              <span class="flex items-center gap-2.5">
                <Music class="w-4 h-4" :class="audio.bgmEnabled ? 'text-[#0EA5E9]' : 'text-gray-400'" />
                <span>Island Music</span>
              </span>
              <span class="text-[11px] font-bold" :class="audio.bgmEnabled ? 'text-[#0284C7]' : 'text-gray-400'">
                {{ audio.bgmEnabled ? 'On' : 'Off' }}
              </span>
            </button>

            <button
              v-if="audio.bgmEnabled && audio.bgmTracks.length > 1"
              type="button"
              @click="audio.nextBgmTrack()"
              class="flex items-center justify-between px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50 cursor-pointer"
            >
              <span class="flex items-center gap-2.5">
                <SkipForward class="w-4 h-4 text-[#0EA5E9]" />
                <span>Next Track</span>
              </span>
              <span class="text-[11px] font-bold text-gray-400 truncate max-w-[90px]">
                {{ audio.currentBgmTrack?.title }}
              </span>
            </button>

            <RouterLink
              to="/settings"
              @click="audio.sfx.playClick(); mobileMenuOpen = false"
              class="flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-xs font-extrabold text-gray-700 hover:bg-slate-50"
            >
              <Settings class="w-4 h-4 text-gray-600" />
              <span>Settings</span>
            </RouterLink>

            <button
              type="button"
              @click="handleLogout"
              class="flex items-center gap-2.5 px-2.5 py-2 rounded-xl text-xs font-extrabold text-rose-600 hover:bg-rose-50 cursor-pointer border-t border-slate-100 mt-0.5 pt-2"
            >
              <LogOut class="w-4 h-4" />
              <span>Sign Out</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  </header>
</template>
