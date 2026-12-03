<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { X, Heart, RotateCcw, CheckCircle2, Sprout } from 'lucide-vue-next';
import MultipleChoiceEx from '../components/exercises/MultipleChoiceEx.vue';
import FillBlankEx from '../components/exercises/FillBlankEx.vue';
import MatchPairsEx from '../components/exercises/MatchPairsEx.vue';
import OrderSequenceEx from '../components/exercises/OrderSequenceEx.vue';
import TrueFalseSpotEx from '../components/exercises/TrueFalseSpotEx.vue';
import GuidedActivityEx from '../components/exercises/GuidedActivityEx.vue';
import FeedbackBanner from '../components/exercises/FeedbackBanner.vue';
import SproutMascot from '../components/SproutMascot.vue';
import AiTutorBubble from '../components/AiTutorBubble.vue';
import { apiRequest } from '../api/client';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type { Exercise, MistakeReviewItem, TutorStepContext } from '../types';

const route = useRoute();
const router = useRouter();
const auth = useAuthStore();
const audio = useAudioStore();

const topicId = computed(() => route.params.id as string | undefined);
const items = ref<MistakeReviewItem[]>([]);
const idx = ref(0);
const loading = ref(true);
const done = ref(false);
const xpTotal = ref(0);

const mcChoice = ref<number | null>(null);
const fillAnswers = ref<(string | null)[]>([]);
const orderedItems = ref<string[]>([]);
const tfChoice = ref<boolean | null>(null);
const guidedReady = ref(false);
const guidedConfidence = ref<'nailed' | 'mostly' | 'tricky' | null>(null);
const checked = ref(false);
const lastCorrect = ref(false);
const lastExplanation = ref('');
const lastMisconception = ref('');

const isCozyMode = computed(() => (auth.user?.practice_mode ?? 'cozy') !== 'challenge');

const current = computed(() => items.value[idx.value] || null);

const canCheck = computed(() => {
  const ex = current.value?.exercise_snapshot;
  if (!ex) return false;
  if (ex.type === 'multiple_choice') return mcChoice.value !== null;
  if (ex.type === 'fill_blank') return fillAnswers.value.length > 0 && fillAnswers.value.every(Boolean);
  if (ex.type === 'order_sequence') return orderedItems.value.length > 0;
  if (ex.type === 'true_false_spot') return tfChoice.value !== null;
  if (ex.type === 'guided_activity') return guidedReady.value;
  return false;
});

function resetInputs() {
  mcChoice.value = null;
  fillAnswers.value = [];
  orderedItems.value = [];
  tfChoice.value = null;
  guidedReady.value = false;
  guidedConfidence.value = null;
  checked.value = false;
}

onMounted(async () => {
  try {
    const endpoint = topicId.value ? `/topics/${topicId.value}/mistakes` : '/mistakes/due';
    items.value = await apiRequest<MistakeReviewItem[]>(endpoint);
    if (items.value.length === 0) done.value = true;
  } finally {
    loading.value = false;
  }
});

function evalEx(ex: Exercise): boolean {
  if (ex.type === 'multiple_choice') return mcChoice.value === ex.correct_index;
  if (ex.type === 'fill_blank') {
    return ex.correct_answers.every(
      (a, i) => (fillAnswers.value[i] || '').trim().toLowerCase() === a.trim().toLowerCase(),
    );
  }
  if (ex.type === 'order_sequence') return ex.items.every((it, i) => orderedItems.value[i] === it);
  if (ex.type === 'true_false_spot') return tfChoice.value === ex.is_true;
  if (ex.type === 'guided_activity') return guidedConfidence.value !== 'tricky';
  return true;
}

async function recordOutcome(wasCorrect: boolean) {
  const item = current.value;
  if (!item) return;
  checked.value = true;
  lastCorrect.value = wasCorrect;
  lastExplanation.value =
    item.exercise_snapshot.explanation ||
    (item.exercise_snapshot.type === 'guided_activity'
      ? 'Great work completing this hands-on activity!'
      : '');
  lastMisconception.value = item.exercise_snapshot.misconception_note || '';

  if (wasCorrect) {
    audio.sfx.playCorrect(2);
  } else {
    audio.sfx.playWrong();
  }

  const res = await apiRequest<{ xp_earned: number; hearts: number }>(`/mistakes/${item.id}/review`, {
    method: 'POST',
    body: JSON.stringify({ was_correct: wasCorrect }),
  });
  xpTotal.value += res.xp_earned;
  if (auth.user) {
    auth.user.hearts = res.hearts;
    auth.user.total_xp += res.xp_earned;
  }
}

function checkAnswer() {
  if (!current.value) return;
  const ok = evalEx(current.value.exercise_snapshot);
  recordOutcome(ok);
}

function nextItem() {
  if (idx.value + 1 < items.value.length) {
    idx.value += 1;
    resetInputs();
  } else {
    audio.sfx.playLevelComplete();
    done.value = true;
  }
}

function exitReview() {
  audio.sfx.playClick();
  router.push(topicId.value ? `/topics/${topicId.value}` : '/');
}

const tutorStepContext = computed<TutorStepContext | null>(() => {
  if (!current.value || done.value) return null;
  return {
    kind: 'review',
    id: current.value.exercise_id,
    label: 'Mistake Review',
    checked: checked.value,
    wasCorrect: checked.value ? lastCorrect.value : undefined,
  };
});

const tutorBottomOffsetClass = computed(() => {
  if (checked.value && !done.value) {
    return 'bottom-52 sm:bottom-36';
  }
  if (
    !loading.value &&
    !done.value &&
    current.value &&
    !checked.value &&
    current.value.exercise_snapshot.type !== 'match_pairs'
  ) {
    return 'bottom-24';
  }
  return 'bottom-5 sm:bottom-6';
});
</script>

<template>
  <div class="min-h-screen flex flex-col bg-[#F5F8F6]">
    <header class="bg-white border-b-2 border-[#E2E8F0] px-4 py-3 sticky top-0 z-30">
      <div class="max-w-3xl mx-auto flex items-center justify-between gap-2 sm:gap-4">
        <button @click="exitReview" class="p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer shrink-0">
          <X class="w-6 h-6" />
        </button>
        <div class="font-display font-bold text-sm sm:text-base flex items-center gap-1.5 sm:gap-2 min-w-0 truncate">
          <RotateCcw class="w-4 h-4 text-[#0EA5E9] shrink-0" />
          <span class="truncate">Spaced Review ({{ Math.min(idx + 1, items.length) }}/{{ items.length }})</span>
        </div>
        <div
          v-if="isCozyMode"
          class="px-2.5 py-1 rounded-full bg-emerald-100 text-[#059669] font-extrabold text-xs flex items-center gap-1 shrink-0"
        >
          <Sprout class="w-3.5 h-3.5" />
          <span class="hidden sm:inline">Cozy</span>
        </div>
        <div v-else class="flex items-center gap-1 font-extrabold text-rose-500 shrink-0">
          <Heart class="w-5 h-5 fill-rose-500" />
          {{ auth.user?.hearts ?? 5 }}
        </div>
      </div>
    </header>

    <main class="flex-1 max-w-3xl w-full mx-auto px-4 py-5 sm:py-8 pb-56 sm:pb-44">
      <div v-if="loading" class="text-center py-16 font-bold text-gray-500">
        Loading due reviews...
      </div>

      <div v-else-if="done" class="card-chunky p-5 sm:p-8 text-center space-y-5 mt-4 sm:mt-8">
        <div class="flex justify-center">
          <SproutMascot mood="celebrating" :size="96" />
        </div>
        <h2 class="font-display text-3xl font-bold text-[#059669]">
          {{ items.length === 0 ? 'All Caught Up!' : 'Review Complete!' }}
        </h2>
        <p class="text-gray-600 font-semibold">
          {{
            items.length === 0
              ? 'You have zero due mistakes right now. Keep building your streak!'
              : `Great active recall! You earned +${xpTotal} XP and strengthened your memory.`
          }}
        </p>
        <button @click="exitReview" class="btn-3d btn-green px-8 py-3 text-sm">
          Done
        </button>
      </div>

      <div v-else-if="current" class="space-y-5">
        <div class="text-xs font-extrabold uppercase tracking-wide text-gray-400">
          {{ current.topic_title }} • {{ current.level_title }}
        </div>

        <MultipleChoiceEx
          v-if="current.exercise_snapshot.type === 'multiple_choice'"
          :exercise="current.exercise_snapshot"
          :selected-index="mcChoice"
          :checked="checked"
          @select="(i) => (mcChoice = i)"
        />
        <FillBlankEx
          v-else-if="current.exercise_snapshot.type === 'fill_blank'"
          :exercise="current.exercise_snapshot"
          :checked="checked"
          @update="(a) => (fillAnswers = a)"
        />
        <MatchPairsEx
          v-else-if="current.exercise_snapshot.type === 'match_pairs'"
          :exercise="current.exercise_snapshot"
          :checked="checked"
          @completed="(hadMistake) => recordOutcome(!hadMistake)"
        />
        <OrderSequenceEx
          v-else-if="current.exercise_snapshot.type === 'order_sequence'"
          :exercise="current.exercise_snapshot"
          :checked="checked"
          @update="(it) => (orderedItems = it)"
        />
        <TrueFalseSpotEx
          v-else-if="current.exercise_snapshot.type === 'true_false_spot'"
          :exercise="current.exercise_snapshot"
          :selected="tfChoice"
          :checked="checked"
          @select="(v) => (tfChoice = v)"
        />
        <GuidedActivityEx
          v-else-if="current.exercise_snapshot.type === 'guided_activity'"
          :exercise="current.exercise_snapshot"
          :checked="checked"
          @ready-change="(p) => { guidedReady = p.canComplete; guidedConfidence = p.confidence; }"
        />
      </div>
    </main>

    <footer
      v-if="!loading && !done && current && !checked && current.exercise_snapshot.type !== 'match_pairs'"
      class="fixed bottom-0 inset-x-0 bg-white border-t-2 border-[#E2E8F0] p-4"
    >
      <div class="max-w-3xl mx-auto flex justify-end">
        <button
          v-if="current.exercise_snapshot.type === 'guided_activity'"
          :disabled="!canCheck"
          @click="checkAnswer"
          class="btn-3d btn-green px-8 py-3 text-sm w-full sm:w-auto"
        >
          <CheckCircle2 class="w-4 h-4" />
          Done with Exercise
        </button>
        <button
          v-else
          :disabled="!canCheck"
          @click="checkAnswer"
          class="btn-3d btn-blue px-8 py-3 text-sm w-full sm:w-auto"
        >
          Check Answer
        </button>
      </div>
    </footer>

    <FeedbackBanner
      :visible="checked && !done"
      :is-correct="lastCorrect"
      :cozy-mode="isCozyMode"
      :title="current?.exercise_snapshot.type === 'guided_activity' ? 'Exercise Completed!' : undefined"
      :explanation="lastExplanation"
      :misconception-note="lastMisconception"
      @continue="nextItem"
    />

    <AiTutorBubble
      v-if="auth.canUseAi && current && !done"
      :topic-id="current.topic_id"
      :topic-title="current.topic_title || undefined"
      :level-id="current.level_id"
      :level-title="current.level_title || undefined"
      :step-context="tutorStepContext"
      :bottom-offset-class="tutorBottomOffsetClass"
    />
  </div>
</template>
