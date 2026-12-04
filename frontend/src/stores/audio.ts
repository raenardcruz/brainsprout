import { defineStore } from 'pinia';
import { ref } from 'vue';
import { sfx } from '../audio/sfx';
import { apiRequest } from '../api/client';

export const useAudioStore = defineStore('audio', () => {
  const enabled = ref(true);
  const volume = ref(0.7);
  const bgmEnabled = ref(false);
  const bgmVolume = ref(0.35);

  function syncFromUser(
    soundEnabled: boolean,
    soundVolume: number,
    nextBgmEnabled = false,
    nextBgmVolume = 0.35,
  ) {
    enabled.value = soundEnabled;
    volume.value = soundVolume;
    bgmEnabled.value = nextBgmEnabled;
    bgmVolume.value = nextBgmVolume;
    sfx.configure(soundEnabled, soundVolume);
    sfx.configureBgm(nextBgmEnabled, nextBgmVolume);
  }

  async function updateSettings(nextEnabled: boolean, nextVolume: number, persist = true) {
    enabled.value = nextEnabled;
    volume.value = nextVolume;
    sfx.configure(nextEnabled, nextVolume);
    if (persist) {
      await apiRequest('/auth/me/preferences', {
        method: 'PATCH',
        body: JSON.stringify({
          sound_enabled: nextEnabled,
          sound_volume: nextVolume,
        }),
      }).catch(() => {});
    }
  }

  async function updateBgmSettings(nextEnabled: boolean, nextVolume: number, persist = true) {
    bgmEnabled.value = nextEnabled;
    bgmVolume.value = nextVolume;
    sfx.configureBgm(nextEnabled, nextVolume);
    if (persist) {
      await apiRequest('/auth/me/preferences', {
        method: 'PATCH',
        body: JSON.stringify({
          bgm_enabled: nextEnabled,
          bgm_volume: nextVolume,
        }),
      }).catch(() => {});
    }
  }

  function toggleMute() {
    updateSettings(!enabled.value, volume.value, true);
  }

  function toggleBgm() {
    updateBgmSettings(!bgmEnabled.value, bgmVolume.value, true);
  }

  return {
    enabled,
    volume,
    bgmEnabled,
    bgmVolume,
    syncFromUser,
    updateSettings,
    updateBgmSettings,
    toggleMute,
    toggleBgm,
    sfx,
  };
});
