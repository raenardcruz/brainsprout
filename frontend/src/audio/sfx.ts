// Procedural Web Audio API Game Sound Synthesizer + Cozy Island BGM for BrainSprout
// Ultra-low latency SFX + optional looping island BGM with Web Audio fallback.

class GameSoundEngine {
  private ctx: AudioContext | null = null;
  private enabled = true;
  private volume = 0.7;
  private bgmEnabled = false;
  private bgmVolume = 0.35;
  private bgmAudio: HTMLAudioElement | null = null;
  private bgmAttempted = false;

  public configure(enabled: boolean, volume: number) {
    this.enabled = enabled;
    this.volume = Math.max(0, Math.min(1, volume));
  }

  public configureBgm(enabled: boolean, volume: number) {
    this.bgmEnabled = enabled;
    this.bgmVolume = Math.max(0, Math.min(1, volume));
    if (this.bgmAudio) {
      this.bgmAudio.volume = this.bgmVolume;
    }
    if (this.bgmEnabled) {
      this.startBgm();
    } else {
      this.stopBgm();
    }
  }

  public startBgm() {
    if (!this.bgmEnabled || typeof window === 'undefined') return;
    if (!this.bgmAudio) {
      const audio = new Audio();
      audio.loop = true;
      audio.volume = this.bgmVolume;
      // Prefer webm if supported, fallback to m4a
      if (audio.canPlayType('audio/webm; codecs="opus"') || audio.canPlayType('audio/webm')) {
        audio.src = '/audio/bgm.webm';
      } else {
        audio.src = '/audio/bgm.m4a';
      }
      this.bgmAudio = audio;
    }
    this.bgmAudio.volume = this.bgmVolume;
    if (this.bgmAudio.paused) {
      this.bgmAudio.play().catch(() => {
        // Browser autoplay policy may wait for user interaction
        if (!this.bgmAttempted) {
          this.bgmAttempted = true;
          const resume = () => {
            if (this.bgmEnabled && this.bgmAudio?.paused) {
              this.bgmAudio.play().catch(() => {});
            }
            window.removeEventListener('pointerdown', resume);
          };
          window.addEventListener('pointerdown', resume, { once: true });
        }
      });
    }
  }

  public stopBgm() {
    if (this.bgmAudio && !this.bgmAudio.paused) {
      this.bgmAudio.pause();
    }
  }

  private ensureContext(): AudioContext | null {
    if (!this.enabled || this.volume <= 0.01) return null;
    if (typeof window === 'undefined') return null;

    if (!this.ctx) {
      const AudioCtx =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      if (!AudioCtx) return null;
      this.ctx = new AudioCtx();
    }
    if (this.ctx.state === 'suspended') {
      this.ctx.resume().catch(() => {});
    }
    return this.ctx;
  }

  private playTone(
    freq: number,
    duration: number,
    type: OscillatorType,
    gainPeak: number,
    delay = 0,
    endFreq?: number,
  ) {
    const ctx = this.ensureContext();
    if (!ctx) return;

    const now = ctx.currentTime + delay;
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();

    osc.type = type;
    osc.frequency.setValueAtTime(freq, now);
    if (endFreq !== undefined) {
      osc.frequency.exponentialRampToValueAtTime(Math.max(40, endFreq), now + duration);
    }

    const peak = Math.max(0.001, gainPeak * this.volume);
    gain.gain.setValueAtTime(0.0001, now);
    gain.gain.linearRampToValueAtTime(peak, now + 0.012);
    gain.gain.exponentialRampToValueAtTime(0.0001, now + duration);

    osc.connect(gain);
    gain.connect(ctx.destination);

    osc.start(now);
    osc.stop(now + duration + 0.02);
  }

  public playClick() {
    this.playTone(520, 0.055, 'triangle', 0.14, 0, 680);
  }

  public playSelect() {
    this.playTone(440, 0.06, 'sine', 0.15, 0, 560);
  }

  public playCorrect(combo = 1) {
    // Climb gently by semitones as combo grows
    const semitoneBoost = Math.min(combo - 1, 7);
    const mult = Math.pow(2, semitoneBoost / 12);
    this.playTone(523.25 * mult, 0.12, 'triangle', 0.24, 0);
    this.playTone(659.25 * mult, 0.18, 'triangle', 0.26, 0.075);
    if (combo >= 3) {
      this.playTone(783.99 * mult, 0.2, 'sine', 0.2, 0.14);
    }
  }

  public playWrong() {
    // Sympathetic warm descending cue
    this.playTone(260, 0.15, 'triangle', 0.22, 0, 210);
    this.playTone(215, 0.22, 'sawtooth', 0.1, 0.1, 165);
  }

  public playMatch() {
    this.playTone(587.33, 0.09, 'sine', 0.2, 0);
    this.playTone(880, 0.14, 'triangle', 0.2, 0.06);
  }

  public playHeartLost() {
    this.playTone(330, 0.12, 'sine', 0.2, 0, 220);
    this.playTone(220, 0.2, 'sine', 0.18, 0.1, 140);
  }

  public playLevelComplete() {
    const notes = [523.25, 659.25, 783.99, 1046.5];
    notes.forEach((freq, i) => {
      this.playTone(freq, i === 3 ? 0.42 : 0.15, 'triangle', 0.26, i * 0.09);
    });
    this.playTone(1318.5, 0.35, 'sine', 0.14, 0.32);
  }

  public playUnitReady() {
    this.playTone(659.25, 0.12, 'sine', 0.14, 0);
    this.playTone(987.77, 0.2, 'sine', 0.15, 0.09);
  }

  public playSail() {
    this.playTone(329.63, 0.16, 'sine', 0.14, 0, 440);
    this.playTone(440, 0.22, 'triangle', 0.15, 0.09, 523.25);
  }

  public playBuild() {
    this.playTone(220, 0.08, 'triangle', 0.22, 0, 180);
    this.playTone(440, 0.12, 'triangle', 0.2, 0.07);
    this.playTone(659.25, 0.18, 'sine', 0.2, 0.14);
  }

  public playFogClear() {
    const notes = [523.25, 659.25, 783.99, 1046.5, 1318.5];
    notes.forEach((freq, i) => {
      this.playTone(freq, 0.22, 'sine', 0.18, i * 0.06);
    });
  }

  public playShieldActivate() {
    this.playTone(392, 0.15, 'sine', 0.18, 0, 587.33);
    this.playTone(587.33, 0.24, 'triangle', 0.2, 0.08, 783.99);
  }

  public playSimulateFog() {
    this.playTone(293.66, 0.22, 'sine', 0.16, 0, 220);
    this.playTone(220, 0.3, 'sine', 0.14, 0.1, 174.61);
  }
}

export const sfx = new GameSoundEngine();
