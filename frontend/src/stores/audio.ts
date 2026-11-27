import { defineStore } from 'pinia';
import { ref } from 'vue';
import { sfx } from '../audio/sfx';
import { apiRequest } from '../api/client';

export const useAudioStore = defineStore('audio', () => {
  const enabled = ref(true);
  const volume = ref(0.7);

  function syncFromUser(soundEnabled: boolean, soundVolume: number) {
    enabled.value = soundEnabled;
    volume.value = soundVolume;
    sfx.configure(soundEnabled, soundVolume);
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

  function toggleMute() {
    updateSettings(!enabled.value, volume.value, true);
  }

  return {
    enabled,
    volume,
    syncFromUser,
    updateSettings,
    toggleMute,
    sfx,
  };
});
