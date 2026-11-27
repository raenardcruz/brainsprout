<script setup lang="ts">
import { ref, watch } from 'vue';
import { Sparkles, X, AlertCircle } from 'lucide-vue-next';
import SproutMascot from './SproutMascot.vue';
import { useTopicsStore } from '../stores/topics';
import { useAudioStore } from '../stores/audio';

const props = defineProps<{
  open: boolean;
  initialPrompt?: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'created', topicId: string): void;
}>();

const topicsStore = useTopicsStore();
const audio = useAudioStore();

const prompt = ref('');
const difficulty = ref<'beginner' | 'intermediate' | 'advanced'>('beginner');
const learningGoal = ref('');
const unitsCount = ref(3);
const loading = ref(false);
const errorMsg = ref('');

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      prompt.value = props.initialPrompt || '';
      errorMsg.value = '';
    }
  },
);

async function submit() {
  if (prompt.value.trim().length < 3) {
    errorMsg.value = 'Tell Sprout what you want to learn (at least 3 characters).';
    return;
  }
  audio.sfx.playClick();
  loading.value = true;
  errorMsg.value = '';
  try {
    const created = await topicsStore.createTopic({
      prompt: prompt.value.trim(),
      difficulty: difficulty.value,
      learning_goal: learningGoal.value.trim() || 'Deep understanding and long-term recall',
      units_count: unitsCount.value,
    });
    audio.sfx.playUnitReady();
    emit('created', created.id);
  } catch (err) {
    audio.sfx.playWrong();
    errorMsg.value = err instanceof Error ? err.message : 'Failed to generate course';
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <div
    v-if="open"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-xs"
  >
    <div class="card-chunky w-full max-w-lg max-h-[90dvh] overflow-y-auto p-5 sm:p-6 relative">
      <button
        v-if="!loading"
        @click="emit('close')"
        class="absolute top-4 right-4 p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer"
      >
        <X class="w-5 h-5" />
      </button>

      <div v-if="loading" class="py-8 text-center space-y-4">
        <div class="flex justify-center">
          <SproutMascot mood="thinking" :size="108" />
        </div>
        <h3 class="font-display text-2xl font-bold text-[#1E293B]">
          Sprout is crafting your course!
        </h3>
        <p class="text-gray-500 font-semibold max-w-sm mx-auto">
          Designing your learning roadmap & Unit 1 exercises for maximum retention. Units 2+ will keep building in the background!
        </p>
        <div class="flex justify-center gap-2 pt-2">
          <span class="w-3 h-3 rounded-full bg-[#10B981] animate-bounce" style="animation-delay: 0ms" />
          <span class="w-3 h-3 rounded-full bg-[#0EA5E9] animate-bounce" style="animation-delay: 150ms" />
          <span class="w-3 h-3 rounded-full bg-[#F59E0B] animate-bounce" style="animation-delay: 300ms" />
        </div>
      </div>

      <form v-else @submit.prevent="submit" class="space-y-5">
        <div class="flex items-center gap-3">
          <SproutMascot mood="excited" :size="58" />
          <div>
            <h2 class="font-display text-2xl font-bold">New Learning Quest</h2>
            <p class="text-sm text-gray-500 font-semibold">
              AI builds interactive lessons, quizzes & memory hooks
            </p>
          </div>
        </div>

        <div
          v-if="errorMsg"
          class="flex items-start gap-2.5 p-3 rounded-2xl bg-rose-50 border-2 border-rose-200 text-rose-700 text-sm font-bold"
        >
          <AlertCircle class="w-5 h-5 shrink-0 mt-0.5" />
          <span>{{ errorMsg }}</span>
        </div>

        <div>
          <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
            What do you want to learn?
          </label>
          <input
            v-model="prompt"
            type="text"
            placeholder="e.g., Rust Ownership & Lifetimes, Conversational Japanese, Music Theory..."
            class="w-full px-4 py-3 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-bold text-base"
            required
          />
        </div>

        <div>
          <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
            Starting Level
          </label>
          <div class="grid grid-cols-3 gap-1.5 sm:gap-2">
            <button
              v-for="d in (['beginner', 'intermediate', 'advanced'] as const)"
              :key="d"
              type="button"
              @click="difficulty = d; audio.sfx.playSelect()"
              class="py-2.5 px-1.5 sm:px-3 rounded-2xl border-2 font-extrabold capitalize text-xs sm:text-sm cursor-pointer transition-all truncate"
              :class="
                difficulty === d
                  ? 'border-[#10B981] bg-green-50 text-[#059669]'
                  : 'border-[#E2E8F0] bg-white text-gray-600 hover:bg-gray-50'
              "
            >
              {{ d }}
            </button>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
          <div>
            <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
              Units ({{ unitsCount }})
            </label>
            <input
              v-model.number="unitsCount"
              type="range"
              min="2"
              max="5"
              class="w-full accent-[#10B981]"
            />
            <div class="flex justify-between text-xs font-bold text-gray-400">
              <span>2 quick</span>
              <span>3 standard</span>
              <span>5 deep</span>
            </div>
          </div>

          <div>
            <label class="block text-sm font-extrabold uppercase tracking-wide text-gray-500 mb-1.5">
              Goal (Optional)
            </label>
            <input
              v-model="learningGoal"
              type="text"
              placeholder="e.g., Build real apps"
              class="w-full px-3 py-2 rounded-2xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none font-semibold text-sm"
            />
          </div>
        </div>

        <div class="flex flex-col-reverse sm:flex-row sm:justify-end gap-2.5 sm:gap-3 pt-2">
          <button type="button" @click="emit('close')" class="btn-3d btn-white px-5 py-3 text-sm w-full sm:w-auto">
            Cancel
          </button>
          <button type="submit" class="btn-3d btn-green px-6 py-3 text-sm w-full sm:w-auto">
            <Sparkles class="w-4 h-4" />
            Generate Course
          </button>
        </div>
      </form>
    </div>
  </div>
</template>
