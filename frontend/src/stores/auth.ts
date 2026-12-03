import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { apiRequest } from '../api/client';
import type { UserProfile } from '../types';
import { useAudioStore } from './audio';

export const useAuthStore = defineStore('auth', () => {
  const user = ref<UserProfile | null>(null);
  const initialized = ref(false);
  const canUseAi = computed(() =>
    Boolean(user.value && (user.value.is_admin || user.value.ai_approved)),
  );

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
  ): Promise<UserProfile> {
    const profile = await apiRequest<UserProfile>('/auth/register', {
      method: 'POST',
      body: JSON.stringify({ username, email, display_name, password }),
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
    canUseAi,
    fetchMe,
    login,
    register,
    logout,
    refillHearts,
  };
});
