<script setup lang="ts">
import { computed } from 'vue';
import {
  Share2,
  Trash2,
  Play,
  Sparkles,
  RotateCcw,
  Trophy,
  FileText,
  Globe,
  Hash,
  Mountain,
  Pencil,
} from 'lucide-vue-next';
import { useAudioStore } from '../stores/audio';
import type { TopicSummary } from '../types';

const props = defineProps<{
  topic: TopicSummary;
}>();

const emit = defineEmits<{
  (e: 'open', id: string): void;
  (e: 'share', topic: TopicSummary): void;
  (e: 'delete', topic: TopicSummary): void;
}>();

const audio = useAudioStore();

const pct = computed(() => {
  if (!props.topic.total_levels) return 0;
  return Math.min(100, Math.round((props.topic.levels_completed / props.topic.total_levels) * 100));
});

const biomeBadge = computed(() => {
  switch (props.topic.biome) {
    case 'autumn':
      return '🍂 Autumn';
    case 'tropical':
      return '🌴 Tropical';
    case 'alpine':
      return '🏔️ Alpine';
    default:
      return '🌿 Meadow';
  }
});
</script>

<template>
  <div
    class="card-chunky p-5 flex flex-col justify-between gap-4 hover:border-[#10B981] transition-colors"
  >
    <div class="space-y-3">
      <div class="flex items-start justify-between gap-3">
        <div class="flex items-center gap-3">
          <div
            class="w-12 h-12 rounded-2xl flex items-center justify-center text-2xl shrink-0 border-2 border-black/5"
            :style="{ backgroundColor: topic.accent_color + '20' }"
          >
            {{ topic.icon_emoji }}
          </div>
          <div>
            <div class="flex items-center gap-2 flex-wrap">
              <h3 class="font-display text-lg font-bold leading-snug text-[#1E293B]">
                {{ topic.title }}
              </h3>
              <span
                v-if="topic.is_public"
                class="inline-flex items-center gap-1 text-[11px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-emerald-100 text-emerald-700"
                title="Published in Public Library"
              >
                <Globe class="w-3 h-3" />
                Public
              </span>
              <span
                v-if="topic.role === 'shared' || topic.role === 'assigned'"
                class="text-[11px] font-extrabold uppercase px-2 py-0.5 rounded-full bg-sky-100 text-sky-700"
              >
                {{ topic.role === 'assigned' ? 'Assigned' : 'Shared' }} by @{{ topic.creator_username }}
              </span>
            </div>
            <div class="flex items-center gap-2 mt-0.5 text-xs font-bold text-gray-500 capitalize flex-wrap">
              <span>{{ topic.difficulty }}</span>
              <span>•</span>
              <span>{{ biomeBadge }}</span>
              <span>•</span>
              <span>{{ topic.ready_units }}/{{ topic.total_units }} units</span>
              <span
                v-if="topic.source_type === 'manual' || topic.source_type === 'imported'"
                class="px-1.5 py-0.5 rounded bg-violet-50 text-violet-700 text-[10px] font-extrabold uppercase"
              >
                {{ topic.source_type }}
              </span>
            </div>
          </div>
        </div>

        <div class="flex items-center gap-1">
          <button
            v-if="topic.role === 'owner'"
            @click.stop="emit('share', topic)"
            class="p-2 rounded-xl hover:bg-sky-50 text-gray-400 hover:text-sky-600 cursor-pointer"
            title="Share Topic"
          >
            <Share2 class="w-4 h-4" />
          </button>
          <button
            @click.stop="emit('delete', topic)"
            class="p-2 rounded-xl hover:bg-rose-50 text-gray-400 hover:text-rose-600 cursor-pointer"
            :title="topic.role === 'owner' ? 'Delete Topic' : 'Leave Shared Topic'"
          >
            <Trash2 class="w-4 h-4" />
          </button>
        </div>
      </div>

      <p class="text-sm text-gray-600 font-semibold line-clamp-2">
        {{ topic.description }}
      </p>

      <!-- Tags -->
      <div v-if="topic.tags && topic.tags.length > 0" class="flex flex-wrap gap-1.5">
        <span
          v-for="tag in topic.tags"
          :key="tag"
          class="inline-flex items-center gap-0.5 px-2.5 py-0.5 rounded-full bg-slate-100 text-slate-700 text-[11px] font-extrabold"
        >
          <Hash class="w-3 h-3 text-slate-400" />
          {{ tag }}
        </span>
      </div>

      <!-- Generation, Document, or Mistake badges -->
      <div class="flex flex-wrap gap-2">
        <span
          v-if="topic.document_count > 0"
          class="inline-flex items-center gap-1 text-xs font-extrabold px-2.5 py-1 rounded-full bg-emerald-100 text-emerald-800"
        >
          <FileText class="w-3.5 h-3.5" />
          {{ topic.document_count }} source doc{{ topic.document_count > 1 ? 's' : '' }}
        </span>
        <span
          v-if="topic.generation_status === 'generating'"
          class="inline-flex items-center gap-1 text-xs font-extrabold px-2.5 py-1 rounded-full bg-amber-100 text-amber-800"
        >
          <Sparkles class="w-3.5 h-3.5 animate-pulse" />
          Generating units in background...
        </span>
        <span
          v-if="topic.due_mistakes_count > 0"
          class="inline-flex items-center gap-1 text-xs font-extrabold px-2.5 py-1 rounded-full bg-rose-100 text-rose-700"
        >
          <RotateCcw class="w-3.5 h-3.5" />
          {{ topic.due_mistakes_count }} mistake{{ topic.due_mistakes_count > 1 ? 's' : '' }} due
        </span>
      </div>
    </div>

    <div class="space-y-3 pt-1">
      <!-- Progress Bar -->
      <div>
        <div class="flex justify-between text-xs font-extrabold text-gray-500 mb-1">
          <span>{{ topic.levels_completed }} / {{ topic.total_levels }} levels</span>
          <span class="flex items-center gap-1 text-amber-600">
            <Trophy class="w-3.5 h-3.5" />
            {{ topic.total_score }} pts • {{ topic.total_xp }} XP
          </span>
        </div>
        <div class="w-full h-3 rounded-full bg-gray-100 overflow-hidden border border-gray-200">
          <div
            class="h-full rounded-full bg-[#10B981] transition-all duration-300"
            :style="{ width: pct + '%' }"
          />
        </div>
      </div>

      <div class="flex flex-wrap gap-2">
        <button
          @click="emit('open', topic.id)"
          class="btn-3d btn-green flex-1 min-w-[130px] py-2.5 text-xs sm:text-sm"
        >
          <Play class="w-4 h-4 fill-current" />
          {{ topic.levels_completed > 0 ? 'Continue Quest' : 'Quest Path' }}
        </button>

        <RouterLink
          :to="`/topics/${topic.id}/island`"
          @click="audio.sfx.playSail()"
          class="btn-3d btn-blue px-3 py-2.5 text-xs sm:text-sm"
          title="Explore this topic as a 3D Island"
        >
          <Mountain class="w-4 h-4" />
          <span>3D Island</span>
        </RouterLink>

        <RouterLink
          v-if="topic.role === 'owner'"
          :to="`/topics/${topic.id}/edit`"
          @click="audio.sfx.playClick()"
          class="btn-3d btn-white px-3 py-2.5 text-xs"
          title="Edit lessons in Visual Studio"
        >
          <Pencil class="w-3.5 h-3.5 text-gray-600" />
          <span>Studio</span>
        </RouterLink>
      </div>
    </div>
  </div>
</template>
