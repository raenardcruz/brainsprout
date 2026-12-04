<script setup lang="ts">
import { ref } from 'vue';
import { Copy, Check, Lightbulb, Sparkles, AlertTriangle, Code2, Volume2, Video, Info } from 'lucide-vue-next';
import type { ContentBlock } from '../../types';

defineProps<{
  blocks: ContentBlock[];
}>();

const copiedId = ref<string | null>(null);

async function copyCode(id: string, code: string) {
  await navigator.clipboard.writeText(code);
  copiedId.value = id;
  setTimeout(() => {
    if (copiedId.value === id) copiedId.value = null;
  }, 1800);
}

function getEmbedUrl(url: string): string | null {
  try {
    const u = new URL(url, window.location.origin);
    if (u.hostname.includes('youtube.com')) {
      const v = u.searchParams.get('v');
      if (v) return `https://www.youtube.com/embed/${v}`;
      if (u.pathname.startsWith('/embed/')) return url;
    }
    if (u.hostname === 'youtu.be') {
      const id = u.pathname.replace(/^\//, '');
      if (id) return `https://www.youtube.com/embed/${id}`;
    }
    if (u.hostname.includes('vimeo.com')) {
      const id = u.pathname.split('/').filter(Boolean).pop();
      if (id && /^\d+$/.test(id)) return `https://player.vimeo.com/video/${id}`;
    }
  } catch {
    return null;
  }
  return null;
}
</script>

<template>
  <div class="space-y-4">
    <template v-for="block in blocks" :key="block.id">
      <!-- Heading -->
      <div v-if="block.type === 'heading'">
        <h3
          v-if="block.level === 1"
          class="font-display text-xl sm:text-2xl font-bold text-[#1E293B]"
        >
          {{ block.text }}
        </h3>
        <h4
          v-else-if="block.level === 2"
          class="font-display text-lg sm:text-xl font-bold text-[#1E293B]"
        >
          {{ block.text }}
        </h4>
        <h5 v-else class="font-display text-base font-bold text-slate-700">
          {{ block.text }}
        </h5>
      </div>

      <!-- Text -->
      <p
        v-else-if="block.type === 'text'"
        class="text-base font-semibold text-gray-700 leading-relaxed whitespace-pre-line"
      >
        {{ block.content }}
      </p>

      <!-- Code -->
      <div
        v-else-if="block.type === 'code'"
        class="rounded-2xl overflow-hidden border-2 border-slate-700 bg-[#0F172A] text-slate-100 shadow-sm"
      >
        <div class="flex items-center justify-between px-3.5 py-2 bg-slate-800/90 border-b border-slate-700 text-xs">
          <div class="flex items-center gap-2 font-bold text-emerald-300">
            <Code2 class="w-4 h-4" />
            <span class="uppercase tracking-wider">{{ block.language || 'code' }}</span>
            <span v-if="block.filename" class="text-slate-400 font-mono normal-case">· {{ block.filename }}</span>
          </div>
          <button
            type="button"
            @click="copyCode(block.id, block.code)"
            class="inline-flex items-center gap-1 px-2 py-1 rounded-lg bg-slate-700 hover:bg-slate-600 text-slate-200 font-bold transition-colors cursor-pointer"
          >
            <Check v-if="copiedId === block.id" class="w-3.5 h-3.5 text-emerald-400" />
            <Copy v-else class="w-3.5 h-3.5" />
            <span>{{ copiedId === block.id ? 'Copied' : 'Copy' }}</span>
          </button>
        </div>
        <pre class="p-4 text-xs sm:text-sm font-mono leading-relaxed overflow-x-auto text-emerald-200"><code>{{ block.code }}</code></pre>
        <div
          v-if="block.caption"
          class="px-3.5 py-2 bg-slate-900/80 border-t border-slate-800 text-xs font-semibold text-slate-400"
        >
          {{ block.caption }}
        </div>
      </div>

      <!-- Image -->
      <figure
        v-else-if="block.type === 'image'"
        class="rounded-2xl overflow-hidden border-2 border-[#E2E8F0] bg-slate-50"
      >
        <img
          :src="block.url"
          :alt="block.alt || block.caption || 'Lesson visual'"
          class="w-full max-h-80 object-contain bg-white"
        />
        <figcaption
          v-if="block.caption"
          class="px-3.5 py-2 text-xs font-bold text-slate-600 bg-slate-50 border-t border-[#E2E8F0]"
        >
          {{ block.caption }}
        </figcaption>
      </figure>

      <!-- Audio -->
      <div
        v-else-if="block.type === 'audio'"
        class="p-4 rounded-2xl border-2 border-sky-200 bg-sky-50/70 space-y-2"
      >
        <div class="flex items-center gap-2 text-xs font-extrabold uppercase tracking-wider text-sky-700">
          <Volume2 class="w-4 h-4" />
          <span>{{ block.title || 'Audio Clip' }}</span>
        </div>
        <audio :src="block.url" controls preload="metadata" class="w-full" />
        <p v-if="block.caption" class="text-xs font-semibold text-sky-900/80">
          {{ block.caption }}
        </p>
      </div>

      <!-- Video -->
      <div
        v-else-if="block.type === 'video'"
        class="rounded-2xl overflow-hidden border-2 border-purple-200 bg-purple-50/50"
      >
        <div class="px-3.5 py-2 flex items-center gap-2 text-xs font-extrabold uppercase tracking-wider text-purple-700 border-b border-purple-100">
          <Video class="w-4 h-4" />
          <span>{{ block.title || 'Video Lesson' }}</span>
        </div>
        <div v-if="getEmbedUrl(block.url)" class="aspect-video bg-black">
          <iframe
            :src="getEmbedUrl(block.url)!"
            class="w-full h-full"
            allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
            allowfullscreen
          />
        </div>
        <video
          v-else
          :src="block.url"
          controls
          preload="metadata"
          class="w-full max-h-96 bg-black"
        />
        <p v-if="block.caption" class="px-3.5 py-2 text-xs font-semibold text-purple-900/80">
          {{ block.caption }}
        </p>
      </div>

      <!-- Callout -->
      <div
        v-else-if="block.type === 'callout'"
        class="p-4 rounded-2xl border-2 flex items-start gap-3"
        :class="{
          'bg-green-50 border-[#10B981]/40 text-[#065F46]': block.variant === 'takeaway',
          'bg-amber-50 border-amber-200 text-amber-900': block.variant === 'mnemonic',
          'bg-sky-50 border-sky-200 text-sky-900': block.variant === 'tip',
          'bg-rose-50 border-rose-200 text-rose-900': block.variant === 'warning',
          'bg-slate-50 border-slate-200 text-slate-800': block.variant === 'example' || !['takeaway','mnemonic','tip','warning'].includes(block.variant),
        }"
      >
        <Lightbulb v-if="block.variant === 'mnemonic'" class="w-5 h-5 text-amber-600 shrink-0 mt-0.5" />
        <AlertTriangle v-else-if="block.variant === 'warning'" class="w-5 h-5 text-rose-600 shrink-0 mt-0.5" />
        <Sparkles v-else-if="block.variant === 'takeaway'" class="w-5 h-5 text-[#059669] shrink-0 mt-0.5" />
        <Info v-else class="w-5 h-5 text-sky-600 shrink-0 mt-0.5" />
        <div class="min-w-0 flex-1">
          <div class="text-xs font-extrabold uppercase tracking-wider opacity-80 mb-0.5">
            {{
              block.title ||
              (block.variant === 'takeaway'
                ? 'Key Takeaway'
                : block.variant === 'mnemonic'
                  ? 'Memory Hook'
                  : block.variant === 'warning'
                    ? 'Watch Out'
                    : block.variant === 'tip'
                      ? 'Pro Tip'
                      : 'Note')
            }}
          </div>
          <div class="text-sm font-bold whitespace-pre-line break-words">{{ block.content }}</div>
        </div>
      </div>

      <!-- Divider -->
      <hr v-else-if="block.type === 'divider'" class="border-t-2 border-[#E2E8F0] my-2" />
    </template>
  </div>
</template>
