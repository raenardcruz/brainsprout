import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { BGM_TRACKS, sfx, type BgmTrack } from '../audio/sfx';
import { apiRequest } from '../api/client';

const BGM_TRACK_STORAGE_KEY = 'brainsprout_bgm_track_id';

function loadSavedBgmTrackId(): string {
  if (typeof window !== 'undefined') {
    try {
      const saved = window.localStorage.getItem(BGM_TRACK_STORAGE_KEY);
      if (saved && BGM_TRACKS.some((t) => t.id === saved)) {
        return saved;
      }
    } catch {
      // Ignore storage errors
    }
  }
  return BGM_TRACKS[0]?.id ?? '';
}

function saveBgmTrackId(trackId: string): void {
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(BGM_TRACK_STORAGE_KEY, trackId);
  } catch {
    // Ignore storage errors
  }
}

export const useAudioStore = defineStore('audio', () => {
  const enabled = ref(true);
  const volume = ref(0.7);
  const bgmEnabled = ref(false);
  const bgmVolume = ref(0.35);
  const currentBgmTrackId = ref(loadSavedBgmTrackId());

  if (currentBgmTrackId.value) {
    sfx.selectBgmTrack(currentBgmTrackId.value);
  }

  sfx.onBgmTrackChange((track) => {
    currentBgmTrackId.value = track.id;
    saveBgmTrackId(track.id);
  });

  const bgmTracks = BGM_TRACKS;
  const currentBgmTrack = computed<BgmTrack | null>(
    () => BGM_TRACKS.find((t) => t.id === currentBgmTrackId.value) ?? BGM_TRACKS[0] ?? null,
  );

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

  function selectBgmTrack(trackId: string) {
    sfx.selectBgmTrack(trackId);
    const active = sfx.getCurrentBgmTrack();
    if (active) {
      currentBgmTrackId.value = active.id;
      saveBgmTrackId(active.id);
    }
  }

  function nextBgmTrack() {
    sfx.nextBgmTrack();
  }

  function prevBgmTrack() {
    sfx.prevBgmTrack();
  }

  return {
    enabled,
    volume,
    bgmEnabled,
    bgmVolume,
    bgmTracks,
    currentBgmTrackId,
    currentBgmTrack,
    syncFromUser,
    updateSettings,
    updateBgmSettings,
    toggleMute,
    toggleBgm,
    selectBgmTrack,
    nextBgmTrack,
    prevBgmTrack,
    sfx,
  };
});
