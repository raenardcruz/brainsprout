<script setup lang="ts">
import { computed } from 'vue';

export type SproutMood =
  | 'idle'
  | 'happy'
  | 'celebrating'
  | 'thinking'
  | 'encouraging'
  | 'excited';

const props = withDefaults(
  defineProps<{
    mood?: SproutMood;
    size?: number;
  }>(),
  {
    mood: 'idle',
    size: 88,
  },
);

const bodyClass = computed(() => {
  if (props.mood === 'celebrating' || props.mood === 'excited') {
    return 'animate-sprout-bounce';
  }
  return '';
});
</script>

<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 120 120"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    :class="bodyClass"
    aria-label="Sprout Mascot"
  >
    <!-- Soft shadow -->
    <ellipse cx="60" cy="110" rx="34" ry="6" fill="#000000" fill-opacity="0.08" />

    <!-- Top stem -->
    <path
      d="M60 32 C60 22, 60 18, 60 15"
      stroke="#46A302"
      stroke-width="6"
      stroke-linecap="round"
    />
    <!-- Left leaf -->
    <path
      d="M60 22 C44 8, 28 14, 34 28 C38 36, 52 32, 60 24 Z"
      fill="#7AE51D"
      stroke="#46A302"
      stroke-width="3"
      stroke-linejoin="round"
    />
    <!-- Right leaf -->
    <path
      d="M60 22 C76 6, 94 14, 86 28 C82 36, 68 32, 60 24 Z"
      fill="#58CC02"
      stroke="#46A302"
      stroke-width="3"
      stroke-linejoin="round"
    />

    <!-- Main sprout body -->
    <rect
      x="24"
      y="30"
      width="72"
      height="74"
      rx="36"
      fill="#58CC02"
      stroke="#46A302"
      stroke-width="4"
    />
    <!-- Belly highlight -->
    <ellipse cx="60" cy="76" rx="22" ry="18" fill="#89E219" />

    <!-- Cheeks -->
    <circle cx="38" cy="67" r="5" fill="#FF9600" fill-opacity="0.45" />
    <circle cx="82" cy="67" r="5" fill="#FF9600" fill-opacity="0.45" />

    <!-- Eyes -->
    <template v-if="mood === 'happy' || mood === 'celebrating'">
      <path d="M40 58 Q46 50 52 58" stroke="#1E293B" stroke-width="4" stroke-linecap="round" fill="none" />
      <path d="M68 58 Q74 50 80 58" stroke="#1E293B" stroke-width="4" stroke-linecap="round" fill="none" />
    </template>
    <template v-else-if="mood === 'thinking'">
      <circle cx="46" cy="56" r="5" fill="#FFFFFF" />
      <circle cx="47" cy="54" r="2.8" fill="#1E293B" />
      <circle cx="74" cy="56" r="5" fill="#FFFFFF" />
      <circle cx="76" cy="54" r="2.8" fill="#1E293B" />
      <path d="M68 48 L80 46" stroke="#46A302" stroke-width="3" stroke-linecap="round" />
    </template>
    <template v-else>
      <circle cx="46" cy="57" r="6" fill="#FFFFFF" />
      <circle cx="47" cy="57" r="3.4" fill="#1E293B" />
      <circle cx="48.5" cy="55.5" r="1.2" fill="#FFFFFF" />
      <circle cx="74" cy="57" r="6" fill="#FFFFFF" />
      <circle cx="75" cy="57" r="3.4" fill="#1E293B" />
      <circle cx="76.5" cy="55.5" r="1.2" fill="#FFFFFF" />
    </template>

    <!-- Mouth -->
    <path
      v-if="mood === 'celebrating' || mood === 'excited'"
      d="M49 69 Q60 82 71 69 Z"
      fill="#1E293B"
    />
    <path
      v-else-if="mood === 'encouraging'"
      d="M52 72 Q60 76 68 72"
      stroke="#1E293B"
      stroke-width="3.5"
      stroke-linecap="round"
      fill="none"
    />
    <path
      v-else-if="mood === 'thinking'"
      d="M54 73 Q60 71 66 73"
      stroke="#1E293B"
      stroke-width="3.5"
      stroke-linecap="round"
      fill="none"
    />
    <path
      v-else
      d="M50 69 Q60 79 70 69"
      stroke="#1E293B"
      stroke-width="3.5"
      stroke-linecap="round"
      fill="none"
    />

    <!-- Celebration sparkles -->
    <template v-if="mood === 'celebrating' || mood === 'excited'">
      <path d="M14 40 L17 34 L20 40 L26 43 L20 46 L17 52 L14 46 L8 43 Z" fill="#FFC800" />
      <path d="M100 32 L102 27 L104 32 L109 34 L104 36 L102 41 L100 36 L95 34 Z" fill="#1CB0F6" />
    </template>
  </svg>
</template>
