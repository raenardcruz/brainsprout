import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { apiRequest } from '../api/client';
import type { UserProfile } from '../types';
import { useAudioStore } from './audio';

export const useAuthStore = defineStore('auth', () => {
  const user = ref<UserProfile | null>(null);
  const initialized = ref(false);
  const isPlatformAdmin = computed(() => Boolean(user.value?.is_admin));
  const isAccountAdmin = computed(
    () => Boolean(user.value && (user.value.is_admin || user.value.role === 'admin')),
  );
  const isStudent = computed(
    () => Boolean(user.value && !user.value.is_admin && user.value.role === 'student'),
  );
  const isEducator = computed(() =>
    Boolean(
      user.value &&
        (user.value.is_admin ||
          user.value.role === 'admin' ||
          user.value.role === 'teacher' ||
          user.value.role === 'parent'),
    ),
  );
  const canViewCopilot = computed(() => isEducator.value);
  const canCreateLessons = computed(() => isEducator.value);
  const canUseAi = computed(() => {
    if (!user.value) return false;
    if (user.value.is_admin) return true;
    if (!user.value.account_ai_enabled) return false;
    return user.value.ai_approved || user.value.role === 'student';
  });
  const canUseQuestPath = computed(() => {
    const mode = user.value?.allowed_game_mode ?? 'both';
    return mode === 'both' || mode === 'quest_path';
  });
  const canUseIslandMode = computed(() => {
    const mode = user.value?.allowed_game_mode ?? 'both';
    return mode === 'both' || mode === 'island_mode';
  });
  const canViewLibrary = computed(() => {
    if (!user.value) return false;
    if (!isStudent.value) return true;
    return user.value.student_library_access !== 'disabled';
  });

  async function fetchMe(): Promise<UserProfile | null> {
    try {
      const profile = await apiRequest<UserProfile>('/auth/me');
      user.value = profile;
      useAudioStore().syncFromUser(
        profile.sound_enabled,
        profile.sound_volume,
        profile.bgm_enabled,
        profile.bgm_volume,
      );
      return profile;
    } catch {
      user.value = null;
      return null;
    } finally {
      initialized.value = true;
    }
  }

  async function login(identifier: string, password: string): Promise<UserProfile> {
    const profile = await apiRequest<UserProfile>('/auth/login', {
      method: 'POST',
      body: JSON.stringify({ identifier, password }),
    });
    user.value = profile;
    initialized.value = true;
    useAudioStore().syncFromUser(
      profile.sound_enabled,
      profile.sound_volume,
      profile.bgm_enabled,
      profile.bgm_volume,
    );
    return profile;
  }

  async function register(
    username: string,
    email: string,
    display_name: string,
    password: string,
    options?: {
      mode?: 'create_account' | 'join_account';
      account_name?: string;
      invite_code?: string;
    },
  ): Promise<UserProfile> {
    const profile = await apiRequest<UserProfile>('/auth/register', {
      method: 'POST',
      body: JSON.stringify({
        username,
        email,
        display_name,
        password,
        mode: options?.mode,
        account_name: options?.account_name,
        invite_code: options?.invite_code,
      }),
    });
    user.value = profile;
    initialized.value = true;
    useAudioStore().syncFromUser(
      profile.sound_enabled,
      profile.sound_volume,
      profile.bgm_enabled,
      profile.bgm_volume,
    );
    return profile;
  }

  async function logout() {
    await apiRequest('/auth/logout', { method: 'POST' }).catch(() => {});
    useAudioStore().sfx.stopBgm();
    user.value = null;
  }

  async function switchAccount(accountId: string): Promise<UserProfile> {
    const profile = await apiRequest<UserProfile>('/auth/switch-account', {
      method: 'POST',
      body: JSON.stringify({ account_id: accountId }),
    });
    user.value = profile;
    return profile;
  }

  async function joinInvite(inviteCode: string): Promise<UserProfile> {
    const profile = await apiRequest<UserProfile>('/auth/join-invite', {
      method: 'POST',
      body: JSON.stringify({ invite_code: inviteCode }),
    });
    user.value = profile;
    return profile;
  }

  async function refillHearts() {
    const res = await apiRequest<{ hearts: number }>('/me/refill-hearts', {
      method: 'POST',
    });
    if (user.value) {
      user.value.hearts = res.hearts;
    }
  }

  return {
    user,
    initialized,
    isPlatformAdmin,
    isAccountAdmin,
    isStudent,
    isEducator,
    canViewCopilot,
    canCreateLessons,
    canUseAi,
    canUseQuestPath,
    canUseIslandMode,
    canViewLibrary,
    fetchMe,
    login,
    register,
    logout,
    switchAccount,
    joinInvite,
    refillHearts,
  };
});
