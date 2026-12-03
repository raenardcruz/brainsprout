<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { X, CloudFog, Shield, RefreshCw, CheckCircle2, XCircle, Sparkles } from 'lucide-vue-next';
import { apiRequest } from '../../api/client';
import { useAudioStore } from '../../stores/audio';
import type {
  IslandTopicDto,
  IslandUnitDto,
  SubmitUnitReviewResponse,
  UnitReviewSetResponse,
} from '../../types';

const props = defineProps<{
  island: IslandTopicDto;
  unit: IslandUnitDto;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'cleared', res: SubmitUnitReviewResponse): void;
  (e: 'clear-fog-shield', unit: IslandUnitDto): void;
  (e: 'ask-sprout', unit: IslandUnitDto): void;
}>();

const audio = useAudioStore();

const loading = ref(true);
const submitting = ref(false);
const errorMsg = ref('');
const reviewSet = ref<UnitReviewSetResponse | null>(null);
const selectedMap = ref<Record<string, number>>({});
const submitResult = ref<SubmitUnitReviewResponse | null>(null);

const allAnswered = computed(() => {
  if (!reviewSet.value || reviewSet.value.questions.length === 0) return false;
  return reviewSet.value.questions.every((q) => selectedMap.value[q.id] !== undefined);
});

async function loadQuestions(fresh = false) {
  loading.value = true;
  errorMsg.value = '';
  selectedMap.value = {};
  submitResult.value = null;
  try {
    reviewSet.value = await apiRequest<UnitReviewSetResponse>(
      `/topics/${props.island.id}/units/${props.unit.id}/review${fresh ? '?fresh=true' : ''}`,
    );
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Could not load review quiz';
  } finally {
    loading.value = false;
  }
}

async function submitReview() {
  if (!reviewSet.value || !allAnswered.value || submitting.value) return;
  submitting.value = true;
  errorMsg.value = '';
  try {
    const answers = reviewSet.value.questions.map((q) => ({
      question_id: q.id,
      selected_option: selectedMap.value[q.id],
    }));
    const res = await apiRequest<SubmitUnitReviewResponse>(
      `/topics/${props.island.id}/units/${props.unit.id}/review/submit`,
      {
        method: 'POST',
        body: JSON.stringify({ answers }),
      },
    );
    submitResult.value = res;
    if (res.passed) {
      audio.sfx.playFogClear();
      emit('cleared', res);
    } else {
      audio.sfx.playWrong();
    }
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to submit review';
  } finally {
    submitting.value = false;
  }
}

onMounted(() => {
  void loadQuestions(false);
});
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4" @click.self="emit('close')">
    <div class="card-chunky w-full max-w-xl max-h-[88vh] flex flex-col overflow-hidden">
      <div class="p-4 sm:p-5 border-b-2 border-[#E2E8F0] flex items-start justify-between gap-3 bg-purple-50/50">
        <div>
          <div class="inline-flex items-center gap-1.5 text-xs font-extrabold uppercase tracking-wider text-purple-700">
            <CloudFog class="w-4 h-4" />
            Fog of Forgetting · Recall Quiz
          </div>
          <h2 class="font-display text-xl font-bold text-[#1E293B] mt-0.5">{{ unit.title }}</h2>
        </div>
        <button @click="emit('close')" class="p-2 rounded-xl hover:bg-white text-gray-400 cursor-pointer">
          <X class="w-5 h-5" />
        </button>
      </div>

      <div class="flex-1 overflow-y-auto p-4 sm:p-5 space-y-4">
        <div v-if="loading" class="py-10 text-center text-sm font-bold text-gray-500">
          Preparing spaced-repetition recall questions...
        </div>

        <div v-else-if="errorMsg" class="p-4 rounded-2xl bg-rose-50 border-2 border-rose-200 text-sm font-bold text-rose-700">
          {{ errorMsg }}
        </div>

        <template v-else-if="reviewSet">
          <div class="flex flex-wrap items-center justify-between gap-2 text-xs font-bold text-gray-500">
            <span>Mastery Lv.{{ reviewSet.mastery_level }} · Pass threshold: 70%</span>
            <div class="flex items-center gap-2">
              <button
                @click="loadQuestions(true)"
                class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xl border border-[#E2E8F0] bg-white hover:bg-gray-50 text-xs font-extrabold text-gray-700 cursor-pointer"
              >
                <RefreshCw class="w-3.5 h-3.5" />
                Fresh AI Questions
              </button>
              <button
                v-if="island.island_shields > 0 && !submitResult?.passed"
                @click="emit('clear-fog-shield', unit)"
                class="inline-flex items-center gap-1 px-2.5 py-1 rounded-xl bg-emerald-100 text-[#059669] text-xs font-extrabold cursor-pointer"
                title="Pause Fog across this island for 48 hours without skipping your recall quiz"
              >
                <Shield class="w-3.5 h-3.5" />
                Pause Fog 48h ({{ island.island_shields }})
              </button>
            </div>
          </div>

          <!-- Questions -->
          <div
            v-for="(q, idx) in reviewSet.questions"
            :key="q.id"
            class="p-4 rounded-2xl border-2 border-[#E2E8F0] bg-white space-y-3"
          >
            <div class="font-bold text-sm text-[#1E293B]">{{ idx + 1 }}. {{ q.prompt }}</div>
            <div class="space-y-2">
              <button
                v-for="(opt, oIdx) in q.options"
                :key="oIdx"
                type="button"
                :disabled="Boolean(submitResult)"
                @click="audio.sfx.playSelect(); selectedMap[q.id] = oIdx"
                class="w-full text-left px-3.5 py-2.5 rounded-xl border-2 text-sm font-bold transition-all cursor-pointer"
                :class="
                  selectedMap[q.id] === oIdx
                    ? 'border-[#8B5CF6] bg-purple-50 text-purple-900'
                    : 'border-[#E2E8F0] hover:border-gray-300 bg-white text-gray-700'
                "
              >
                {{ opt }}
              </button>
            </div>

            <div
              v-if="submitResult"
              class="p-3 rounded-xl text-xs font-bold flex items-start gap-2"
              :class="
                submitResult.results.find((r) => r.question_id === q.id)?.is_correct
                  ? 'bg-emerald-50 text-[#065F46]'
                  : 'bg-rose-50 text-rose-700'
              "
            >
              <CheckCircle2
                v-if="submitResult.results.find((r) => r.question_id === q.id)?.is_correct"
                class="w-4 h-4 shrink-0 mt-0.5"
              />
              <XCircle v-else class="w-4 h-4 shrink-0 mt-0.5" />
              <span>{{ submitResult.results.find((r) => r.question_id === q.id)?.explanation }}</span>
            </div>
          </div>

          <!-- Outcome Summary -->
          <div
            v-if="submitResult"
            class="p-4 rounded-2xl border-2 text-center space-y-1"
            :class="
              submitResult.passed
                ? 'bg-emerald-50 border-[#10B981]/50 text-[#065F46]'
                : 'bg-amber-50 border-amber-300 text-amber-900'
            "
          >
            <div class="font-display text-lg font-bold">
              {{ submitResult.passed ? '✨ Fog Cleared!' : 'Almost there! Review & retry' }}
            </div>
            <div class="text-xs font-extrabold">
              Score: {{ submitResult.score_percent }}% ({{ submitResult.correct_count }}/{{ submitResult.total_count }})
              <template v-if="submitResult.passed">
                · +{{ submitResult.wood_reward }} 🪵 · +{{ submitResult.stone_reward }} 🪨 · +{{ submitResult.xp_reward }} XP
                <span v-if="submitResult.next_interval_days"> · Next review in {{ submitResult.next_interval_days }}d</span>
              </template>
            </div>
          </div>
        </template>
      </div>

      <div class="p-4 border-t-2 border-[#E2E8F0] bg-[#F8FAFC] flex items-center justify-between gap-2">
        <button @click="emit('ask-sprout', unit)" class="btn-3d btn-blue px-3.5 py-2 text-xs">
          <Sparkles class="w-3.5 h-3.5" />
          Ask Sprout
        </button>

        <div class="flex gap-2">
          <button
            v-if="submitResult && !submitResult.passed"
            @click="loadQuestions(false)"
            class="btn-3d btn-gold px-4 py-2 text-xs"
          >
            Try Again
          </button>
          <button
            v-if="!submitResult"
            :disabled="!allAnswered || submitting"
            @click="submitReview"
            class="btn-3d btn-purple px-5 py-2 text-xs"
          >
            {{ submitting ? 'Grading...' : 'Submit Answers' }}
          </button>
          <button v-else @click="emit('close')" class="btn-3d btn-green px-5 py-2 text-xs">
            Done
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
