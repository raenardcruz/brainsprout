<script setup lang="ts">
import { computed } from 'vue';

const props = withDefaults(
  defineProps<{
    accentColor?: string;
    iconEmoji?: string;
  }>(),
  {
    accentColor: '#10B981',
    iconEmoji: '',
  },
);

const safeAccent = computed(() => {
  const raw = (props.accentColor ?? '').trim();
  if (/^#[0-9a-fA-F]{6}$/.test(raw)) {
    return raw;
  }
  if (/^#[0-9a-fA-F]{3}$/.test(raw)) {
    const [, r, g, b] = raw;
    return `#${r}${r}${g}${g}${b}${b}`;
  }
  return '#10B981';
});

const trimmedEmoji = computed(() => (props.iconEmoji ?? '').trim());
</script>

<template>
  <div
    class="topic-bg fixed inset-0 z-0 pointer-events-none overflow-hidden select-none"
    aria-hidden="true"
    :style="{ '--topic-accent': safeAccent }"
  >
    <!-- 1. Ambient gradient wash -->
    <div class="absolute inset-0 topic-wash" />

    <!-- Breathing pastel blobs -->
    <div
      class="topic-blob-a absolute -top-24 -left-24 w-[30rem] h-[30rem] rounded-full opacity-[0.16] blur-[72px]"
      :style="{ backgroundColor: safeAccent }"
    />
    <div
      class="topic-blob-b absolute top-1/3 -right-28 w-[28rem] h-[28rem] rounded-full bg-[#0EA5E9] opacity-[0.12] blur-[68px]"
    />
    <div
      class="topic-blob-c absolute -bottom-24 left-[12%] w-[32rem] h-[26rem] rounded-full opacity-[0.13] blur-[72px]"
      style="background: radial-gradient(circle at 40% 40%, #F59E0B 0%, #10B981 70%);"
    />

    <!-- 2. Soft polka-dot map texture -->
    <div class="absolute inset-0 topic-dots" />

    <!-- 3. Drifting pastel clouds across upper third -->
    <div class="topic-cloud topic-cloud-1 absolute top-[7%] left-0 opacity-75">
      <svg width="160" height="64" viewBox="0 0 160 64" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path
          d="M34 52H128C141.255 52 152 41.7025 152 29C152 17.2877 142.87 7.62426 131.01 6.18562C125.928 2.31307 119.506 0 112.5 0C98.972 0 87.5284 8.63683 83.4896 20.6251C79.8933 18.9436 75.8623 18 71.6 18C57.6435 18 46.1066 28.0815 44.3036 41.1586C42.8453 40.7289 41.2983 40.5 39.7 40.5C30.4768 40.5 23 47.4396 23 56C23 56.0001 27.6 52 34 52Z"
          fill="white"
          fill-opacity="0.72"
        />
      </svg>
    </div>

    <div class="topic-cloud topic-cloud-2 absolute top-[17%] left-0 opacity-65">
      <svg width="124" height="50" viewBox="0 0 124 50" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path
          d="M24 42H102C111.941 42 120 34.165 120 24.5C120 15.6357 113.225 8.30848 104.406 7.16216C100.13 2.75249 94.0846 0 87.3846 0C76.4337 0 67.2025 7.36765 64.573 17.3455C61.6754 15.8473 58.3688 15 54.8462 15C43.7706 15 34.6775 23.2286 33.6335 33.7603C31.787 32.9502 29.7405 32.5 27.5846 32.5C19.5297 32.5 13 38.768 13 46.5C13 46.5001 17.7 42 24 42Z"
          fill="white"
          fill-opacity="0.65"
        />
      </svg>
    </div>

    <div class="topic-cloud topic-cloud-3 absolute top-[26%] left-0 opacity-55">
      <svg width="142" height="56" viewBox="0 0 142 56" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path
          d="M26 48H118C129.046 48 138 39.2696 138 28.5C138 18.6725 130.562 10.542 120.858 9.20554C116.215 3.60642 109.107 0 101.143 0C88.7798 0 78.5245 8.59066 76.1973 19.8656C72.9056 18.0464 69.1005 17 65.0476 17C52.6683 17 42.5028 26.2569 41.3266 38.0793C39.2102 37.0646 36.8427 36.5 34.3333 36.5C25.3127 36.5 18 43.4396 18 52C18 52 21.3 48 26 48Z"
          fill="white"
          fill-opacity="0.58"
        />
      </svg>
    </div>

    <!-- Rolling horizon hills -->
    <div class="topic-hill-back absolute bottom-0 -left-[6%] w-[112%] h-44 sm:h-52">
      <svg
        class="w-full h-full"
        viewBox="0 0 1440 220"
        preserveAspectRatio="none"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
      >
        <path
          d="M0 118C180 42 360 32 540 94C720 156 900 166 1080 96C1260 26 1365 56 1440 88V220H0V118Z"
          :fill="safeAccent"
          fill-opacity="0.08"
        />
      </svg>
    </div>
    <div class="topic-hill-front absolute bottom-0 -left-[6%] w-[112%] h-32 sm:h-40">
      <svg
        class="w-full h-full"
        viewBox="0 0 1440 180"
        preserveAspectRatio="none"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
      >
        <path
          d="M0 78C200 132 420 128 640 72C860 16 1080 28 1260 88C1340 115 1400 112 1440 96V180H0V78Z"
          fill="#10B981"
          fill-opacity="0.06"
        />
      </svg>
    </div>

    <!-- 4. Floating flank accents -->
    <!-- Left flank -->
    <div class="topic-sparkle absolute top-[18%] left-[5%] opacity-55">
      <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path d="M12 1L14.6 9.4L23 12L14.6 14.6L12 23L9.4 14.6L1 12L9.4 9.4L12 1Z" fill="#F59E0B" />
      </svg>
    </div>

    <div class="topic-leaf-a absolute top-[38%] left-[7%] opacity-45">
      <svg width="34" height="28" viewBox="0 0 34 28" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path
          d="M4 22C4 10 14 3 30 4C28 18 18 25 4 22Z"
          fill="#34D399"
          stroke="#10B981"
          stroke-width="2"
          stroke-linejoin="round"
        />
        <path d="M6 21C12 16 19 11 27 6" stroke="#059669" stroke-width="1.6" stroke-linecap="round" />
      </svg>
    </div>

    <div class="topic-float-slow absolute top-[58%] left-[4%] opacity-45">
      <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="12" cy="12" r="8" stroke="#0EA5E9" stroke-width="3" />
      </svg>
    </div>

    <div class="topic-sparkle-delay absolute top-[76%] left-[10%] opacity-45">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path d="M12 2L14.3 9.7L22 12L14.3 14.3L12 22L9.7 14.3L2 12L9.7 9.7L12 2Z" :fill="safeAccent" />
      </svg>
    </div>

    <!-- Right flank -->
    <div class="topic-float-alt absolute top-[15%] right-[6%] opacity-45">
      <svg width="26" height="26" viewBox="0 0 26 26" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="13" cy="13" r="9" stroke="#8B5CF6" stroke-width="3" />
      </svg>
    </div>

    <div class="topic-sparkle-delay absolute top-[32%] right-[11%] opacity-50">
      <svg width="22" height="22" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path d="M12 1L14.6 9.4L23 12L14.6 14.6L12 23L9.4 14.6L1 12L9.4 9.4L12 1Z" fill="#F59E0B" />
      </svg>
    </div>

    <div class="topic-leaf-b absolute top-[52%] right-[5%] opacity-45">
      <svg width="32" height="26" viewBox="0 0 34 28" fill="none" xmlns="http://www.w3.org/2000/svg">
        <path
          d="M30 22C30 10 20 3 4 4C6 18 16 25 30 22Z"
          fill="#10B981"
          stroke="#059669"
          stroke-width="2"
          stroke-linejoin="round"
        />
        <path d="M28 21C22 16 15 11 7 6" stroke="#34D399" stroke-width="1.6" stroke-linecap="round" />
      </svg>
    </div>

    <div class="topic-float-slow absolute top-[73%] right-[9%] opacity-45">
      <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
        <circle cx="12" cy="12" r="7.5" :stroke="safeAccent" stroke-width="3" />
      </svg>
    </div>

    <!-- Subtle frosted topic motif badges on wide screens -->
    <template v-if="trimmedEmoji">
      <div
        class="topic-float-slow hidden xl:flex items-center justify-center absolute top-[24%] left-[3.5%] w-12 h-12 rounded-full bg-white/55 border border-white/80 opacity-40 shadow-xs text-xl"
      >
        {{ trimmedEmoji }}
      </div>
      <div
        class="topic-float-alt hidden xl:flex items-center justify-center absolute top-[65%] left-[12%] w-11 h-11 rounded-full bg-white/55 border border-white/80 opacity-40 shadow-xs text-lg"
      >
        {{ trimmedEmoji }}
      </div>
      <div
        class="topic-float-slow hidden xl:flex items-center justify-center absolute top-[43%] right-[3.5%] w-12 h-12 rounded-full bg-white/55 border border-white/80 opacity-40 shadow-xs text-xl"
      >
        {{ trimmedEmoji }}
      </div>
    </template>
  </div>
</template>

<style scoped>
.topic-wash {
  background: linear-gradient(165deg, #F5F8F6 0%, #F2F8EC 48%, #EEF7E6 100%);
  background: linear-gradient(
    165deg,
    #F5F8F6 0%,
    color-mix(in srgb, var(--topic-accent) 7%, #F5F8F6) 48%,
    #EEF7E6 100%
  );
}

.topic-dots {
  background-image: radial-gradient(rgba(60, 60, 60, 0.045) 1.5px, transparent 1.5px);
  background-size: 30px 30px;
  -webkit-mask-image: radial-gradient(ellipse at 50% 45%, rgba(0, 0, 0, 0.35) 0%, rgba(0, 0, 0, 0.85) 68%, rgba(0, 0, 0, 0.15) 100%);
  mask-image: radial-gradient(ellipse at 50% 45%, rgba(0, 0, 0, 0.35) 0%, rgba(0, 0, 0, 0.85) 68%, rgba(0, 0, 0, 0.15) 100%);
}

.topic-blob-a {
  animation: blob-drift-a 18s ease-in-out infinite alternate;
}

.topic-blob-b {
  animation: blob-drift-b 22s ease-in-out infinite alternate;
}

.topic-blob-c {
  animation: blob-drift-c 26s ease-in-out infinite alternate;
}

.topic-cloud-1 {
  animation: cloud-drift 46s linear infinite;
  animation-delay: -12s;
}

.topic-cloud-2 {
  animation: cloud-drift 56s linear infinite;
  animation-delay: -34s;
}

.topic-cloud-3 {
  animation: cloud-drift 64s linear infinite;
  animation-delay: -22s;
}

.topic-hill-back {
  animation: hill-sway 18s ease-in-out infinite alternate;
}

.topic-hill-front {
  animation: hill-sway 14s ease-in-out infinite alternate-reverse;
}

.topic-float-slow {
  animation: float-bob 7s ease-in-out infinite;
}

.topic-float-alt {
  animation: float-bob 8.5s ease-in-out infinite reverse;
}

.topic-sparkle {
  animation: sparkle-twinkle 4.5s ease-in-out infinite;
}

.topic-sparkle-delay {
  animation: sparkle-twinkle 5.5s ease-in-out infinite;
  animation-delay: -2.2s;
}

.topic-leaf-a {
  animation: leaf-sway 6.5s ease-in-out infinite;
}

.topic-leaf-b {
  animation: leaf-sway 7.5s ease-in-out infinite reverse;
}

@keyframes blob-drift-a {
  0% {
    transform: translate3d(0, 0, 0) scale(1);
  }
  100% {
    transform: translate3d(42px, 34px, 0) scale(1.08);
  }
}

@keyframes blob-drift-b {
  0% {
    transform: translate3d(0, 0, 0) scale(1);
  }
  100% {
    transform: translate3d(-46px, 28px, 0) scale(1.06);
  }
}

@keyframes blob-drift-c {
  0% {
    transform: translate3d(0, 0, 0) scale(1);
  }
  100% {
    transform: translate3d(36px, -28px, 0) scale(1.07);
  }
}

@keyframes cloud-drift {
  0% {
    transform: translate3d(-220px, 0, 0);
  }
  100% {
    transform: translate3d(calc(100vw + 220px), 0, 0);
  }
}

@keyframes hill-sway {
  0% {
    transform: translate3d(-2%, 0, 0);
  }
  100% {
    transform: translate3d(2%, 4px, 0);
  }
}

@keyframes float-bob {
  0%,
  100% {
    transform: translate3d(0, 0, 0) rotate(0deg);
  }
  50% {
    transform: translate3d(0, -12px, 0) rotate(4deg);
  }
}

@keyframes sparkle-twinkle {
  0%,
  100% {
    transform: translate3d(0, 0, 0) scale(0.92) rotate(0deg);
    opacity: 0.35;
  }
  50% {
    transform: translate3d(0, -8px, 0) scale(1.12) rotate(12deg);
    opacity: 0.7;
  }
}

@keyframes leaf-sway {
  0%,
  100% {
    transform: translate3d(0, 0, 0) rotate(-6deg);
  }
  50% {
    transform: translate3d(6px, -10px, 0) rotate(8deg);
  }
}

@media (prefers-reduced-motion: reduce) {
  .topic-blob-a,
  .topic-blob-b,
  .topic-blob-c,
  .topic-cloud-1,
  .topic-cloud-2,
  .topic-cloud-3,
  .topic-hill-back,
  .topic-hill-front,
  .topic-float-slow,
  .topic-float-alt,
  .topic-sparkle,
  .topic-sparkle-delay,
  .topic-leaf-a,
  .topic-leaf-b {
    animation: none !important;
  }
}
</style>
