<script setup lang="ts">
import { computed } from 'vue';
import type { MediaAttachment, ContentBlock } from '../../types';
import ContentBlockRenderer from './ContentBlockRenderer.vue';

const props = defineProps<{
  media: MediaAttachment;
}>();

const syntheticBlocks = computed<ContentBlock[]>(() => {
  const m = props.media;
  if (m.kind === 'code' && m.code) {
    return [
      {
        type: 'code',
        id: 'ex-media-code',
        code: m.code,
        language: m.language || 'text',
        caption: m.caption ?? null,
      },
    ];
  }
  if (m.kind === 'image' && m.url) {
    return [
      {
        type: 'image',
        id: 'ex-media-img',
        url: m.url,
        alt: m.alt ?? null,
        caption: m.caption ?? null,
      },
    ];
  }
  if (m.kind === 'audio' && m.url) {
    return [
      {
        type: 'audio',
        id: 'ex-media-aud',
        url: m.url,
        title: m.caption ?? 'Listen & Answer',
        caption: null,
      },
    ];
  }
  if (m.kind === 'video' && m.url) {
    return [
      {
        type: 'video',
        id: 'ex-media-vid',
        url: m.url,
        title: m.caption ?? 'Watch & Answer',
        caption: null,
      },
    ];
  }
  return [];
});
</script>

<template>
  <div v-if="syntheticBlocks.length > 0" class="mb-4">
    <ContentBlockRenderer :blocks="syntheticBlocks" />
  </div>
</template>
