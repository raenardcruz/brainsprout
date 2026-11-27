<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { Sparkles, AlertCircle, Layers } from 'lucide-vue-next';
import SproutMascot from '../components/SproutMascot.vue';
import { apiRequest } from '../api/client';
import { useAudioStore } from '../stores/audio';
import type { SharePreview } from '../types';

const route = useRoute();
const router = useRouter();
const audio = useAudioStore();

const code = route.params.code as string;
const preview = ref<SharePreview | null>(null);
const loading = ref(true);
const enrolling = ref(false);
const errorMsg = ref('');

onMounted(async () => {
  try {
    preview.value = await apiRequest<SharePreview>(`/share/${code}`);
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Share link is invalid or disabled';
  } finally {
    loading.value = false;
  }
});

async function enroll() {
  audio.sfx.playClick();
  enrolling.value = true;
  try {
    const res = await apiRequest<{ topic_id: string }>(`/share/${code}/enroll`, {
      method: 'POST',
    });
    audio.sfx.playLevelComplete();
    router.push(`/topics/${res.topic_id}`);
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to enroll';
  } finally {
    enrolling.value = false;
  }
}
</script>

<template>
  <div class="max-w-lg mx-auto px-4 py-12">
    <div v-if="loading" class="card-chunky p-8 text-center font-bold text-gray-500">
      Loading shared course preview...
    </div>

    <div v-else-if="errorMsg" class="card-chunky p-8 text-center space-y-4">
      <AlertCircle class="w-12 h-12 text-rose-500 mx-auto" />
      <h2 class="font-display text-2xl font-bold">Cannot Open Share Link</h2>
      <p class="text-sm font-bold text-gray-500">{{ errorMsg }}</p>
      <RouterLink to="/" class="btn-3d btn-white px-6 py-2.5 text-sm">Back Home</RouterLink>
    </div>

    <div v-else-if="preview" class="card-chunky p-7 text-center space-y-5">
      <div class="flex justify-center">
        <SproutMascot mood="excited" :size="92" />
      </div>

      <div
        class="w-16 h-16 rounded-3xl mx-auto flex items-center justify-center text-4xl"
        :style="{ backgroundColor: preview.accent_color + '25' }"
      >
        {{ preview.icon_emoji }}
      </div>

      <div class="space-y-1">
        <div class="text-xs font-extrabold uppercase tracking-wider text-sky-600">
          Shared by @{{ preview.creator_username }}
        </div>
        <h1 class="font-display text-3xl font-bold">{{ preview.title }}</h1>
        <p class="text-sm font-semibold text-gray-600">{{ preview.description }}</p>
      </div>

      <div class="flex justify-center gap-4 text-xs font-extrabold text-gray-500">
        <span class="px-3 py-1.5 rounded-full bg-gray-100 capitalize">{{ preview.difficulty }}</span>
        <span class="px-3 py-1.5 rounded-full bg-gray-100 flex items-center gap-1">
          <Layers class="w-3.5 h-3.5" />
          {{ preview.total_units }} units • {{ preview.total_levels }} levels
        </span>
      </div>

      <button
        v-if="preview.already_enrolled"
        @click="router.push(`/topics/${preview.topic_id}`)"
        class="btn-3d btn-green w-full py-3.5 text-sm"
      >
        Open in My Learning Paths
      </button>
      <button
        v-else
        :disabled="enrolling"
        @click="enroll"
        class="btn-3d btn-blue w-full py-3.5 text-sm"
      >
        <Sparkles class="w-4 h-4" />
        {{ enrolling ? 'Adding...' : 'Add to My Home Page & Start' }}
      </button>
    </div>
  </div>
</template>
