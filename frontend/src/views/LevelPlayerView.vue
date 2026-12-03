<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import confetti from 'canvas-confetti';
import { Heart, Flame, X, Star, RotateCcw, Sparkles, CheckCircle2, Lightbulb, Sprout } from 'lucide-vue-next';

import ConceptCardView from '../components/exercises/ConceptCard.vue';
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
import { useTopicsStore } from '../stores/topics';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type {
  ConceptCard,
  Exercise,
  LevelDto,
  LevelUpdatePayload,
  SubmitLevelResult,
  TutorStepContext,
  UserProfile,
} from '../types';

type QueueStep =
  | { kind: 'concept'; card: ConceptCard }
  | { kind: 'exercise'; exercise: Exercise; isRetry?: boolean };

const route = useRoute();
const router = useRouter();
const topicsStore = useTopicsStore();
const auth = useAuthStore();
const audio = useAudioStore();

const topicId = computed(() => route.params.id as string);
const levelId = computed(() => route.params.levelId as string);
const returnTarget = computed(() =>
  route.query.from === 'island' ? `/topics/${topicId.value}/island` : `/topics/${topicId.value}`,
);
const returnLabel = computed(() =>
  route.query.from === 'island' ? 'Back to 3D Island' : 'Back to Path',
);

const level = ref<LevelDto | null>(null);
const topicTitle = ref('');
const unitTitle = ref('');
const queue = ref<QueueStep[]>([]);
const stepIndex = ref(0);

const hearts = ref(5);
const combo = ref(0);
const maxCombo = ref(0);
const score = ref(0);
const firstTryTotal = ref(0);
const firstTryCorrect = ref(0);
const missedIds = ref<Set<string>>(new Set());

// Per-exercise active input state
const mcChoice = ref<number | null>(null);
const fillAnswers = ref<(string | null)[]>([]);
const orderedItems = ref<string[]>([]);
const tfChoice = ref<boolean | null>(null);
const guidedReady = ref(false);
const guidedConfidence = ref<'nailed' | 'mostly' | 'tricky' | null>(null);

const isCozyMode = computed(() => (auth.user?.practice_mode ?? 'cozy') !== 'challenge');

const checked = ref(false);
const lastCorrect = ref(false);
const lastExplanation = ref('');
const lastMisconception = ref('');
const generatingImg = ref(false);

const outOfHearts = ref(false);
const finished = ref(false);
const submitResult = ref<SubmitLevelResult | null>(null);

const currentStep = computed(() => queue.value[stepIndex.value] || null);
const progressPct = computed(() => {
  if (!queue.value.length) return 0;
  return Math.round(((stepIndex.value + (checked.value ? 1 : 0)) / queue.value.length) * 100);
});

const canCheck = computed(() => {
  const s = currentStep.value;
  if (!s || s.kind === 'concept') return true;
  const ex = s.exercise;
  if (ex.type === 'multiple_choice') return mcChoice.value !== null;
  if (ex.type === 'fill_blank') return fillAnswers.value.length > 0 && fillAnswers.value.every((a) => Boolean(a));
  if (ex.type === 'order_sequence') return orderedItems.value.length > 0;
  if (ex.type === 'true_false_spot') return tfChoice.value !== null;
  if (ex.type === 'guided_activity') return guidedReady.value;
  return false; // match_pairs auto-completes via event
});

function initLevelSession(lvl: LevelDto) {
  level.value = lvl;
  const cards = lvl.content_json?.concept_cards || [];
  const exercises = lvl.content_json?.exercises || [];

  const steps: QueueStep[] = [];
  if (cards.length > 0 && exercises.length > 0) {
    // Interleave concepts gently before their practice waves
    const mid = Math.ceil(exercises.length / 2);
    steps.push({ kind: 'concept', card: cards[0] });
    for (let i = 0; i < mid; i++) {
      steps.push({ kind: 'exercise', exercise: exercises[i] });
    }
    for (let c = 1; c < cards.length; c++) {
      steps.push({ kind: 'concept', card: cards[c] });
    }
    for (let i = mid; i < exercises.length; i++) {
      steps.push({ kind: 'exercise', exercise: exercises[i] });
    }
  } else {
    cards.forEach((c) => steps.push({ kind: 'concept', card: c }));
    exercises.forEach((e) => steps.push({ kind: 'exercise', exercise: e }));
  }

  queue.value = steps;
  stepIndex.value = 0;
  hearts.value = Math.max(1, auth.user?.hearts ?? 5);
  combo.value = 0;
  maxCombo.value = 0;
  score.value = 0;
  firstTryTotal.value = exercises.length;
  firstTryCorrect.value = 0;
  missedIds.value = new Set();
  outOfHearts.value = false;
  finished.value = false;
  submitResult.value = null;
  resetInputState();
}

function resetInputState() {
  mcChoice.value = null;
  fillAnswers.value = [];
  orderedItems.value = [];
  tfChoice.value = null;
  guidedReady.value = false;
  guidedConfidence.value = null;
  checked.value = false;
  lastCorrect.value = false;
  lastExplanation.value = '';
  lastMisconception.value = '';
}

onMounted(async () => {
  const detail = await topicsStore.fetchTopic(topicId.value);
  topicTitle.value = detail.title;
  for (const u of detail.units) {
    const found = u.levels.find((l) => l.id === levelId.value);
    if (found) {
      unitTitle.value = u.title;
      initLevelSession(found);
      break;
    }
  }
});

const tutorStepContext = computed<TutorStepContext | null>(() => {
  if (!level.value) return null;
  if (finished.value) {
    return {
      kind: 'topic',
      label: `${level.value.title} · Completed`,
    };
  }
  if (outOfHearts.value) {
    return {
      kind: 'topic',
      label: `${level.value.title} · Review`,
    };
  }
  const s = currentStep.value;
  if (!s) return null;

  if (s.kind === 'concept') {
    const cards = level.value.content_json?.concept_cards || [];
    const idx = cards.findIndex((c) => c === s.card || (c.id && c.id === s.card.id));
    return {
      kind: 'concept',
      id: s.card.id || undefined,
      index: idx >= 0 ? idx : 0,
      label: `Concept: ${s.card.title}`,
    };
  }

  const exercises = level.value.content_json?.exercises || [];
  const idx = exercises.findIndex((e) => e === s.exercise || (e.id && e.id === s.exercise.id));
  const displayIdx = idx >= 0 ? idx : 0;
  return {
    kind: 'exercise',
    id: s.exercise.id || undefined,
    index: displayIdx,
    label: `Exercise ${displayIdx + 1}`,
    checked: checked.value,
    wasCorrect: checked.value ? lastCorrect.value : undefined,
  };
});

const tutorBottomOffsetClass = computed(() => {
  if (checked.value && !finished.value && !outOfHearts.value) {
    return 'bottom-52 sm:bottom-36';
  }
  if (!finished.value && !outOfHearts.value && currentStep.value && !checked.value) {
    return 'bottom-24';
  }
  return 'bottom-5 sm:bottom-6';
});

function evaluateExercise(ex: Exercise): boolean {
  if (ex.type === 'multiple_choice') {
    return mcChoice.value === ex.correct_index;
  }
  if (ex.type === 'fill_blank') {
    return ex.correct_answers.every(
      (ans, idx) =>
        (fillAnswers.value[idx] || '').trim().toLowerCase() === ans.trim().toLowerCase(),
    );
  }
  if (ex.type === 'order_sequence') {
    return ex.items.every((item, idx) => orderedItems.value[idx] === item);
  }
  if (ex.type === 'true_false_spot') {
    return tfChoice.value === ex.is_true;
  }
  if (ex.type === 'guided_activity') {
    return true;
  }
  return true;
}

function handleAnswerOutcome(ex: Exercise, isCorrect: boolean, isRetry = false) {
  checked.value = true;
  lastCorrect.value = isCorrect;
  lastExplanation.value =
    ex.explanation ||
    (ex.type === 'guided_activity' ? 'Great work completing this hands-on activity!' : '');
  lastMisconception.value = ex.misconception_note || '';

  if (isCorrect) {
    combo.value += 1;
    maxCombo.value = Math.max(maxCombo.value, combo.value);
    score.value += 100 + combo.value * 15;
    if (!isRetry) firstTryCorrect.value += 1;
    if (ex.type === 'guided_activity' && guidedConfidence.value === 'tricky') {
      // No penalty for honest self-assessment, just schedule for spaced review & Co-Pilot insights
      missedIds.value.add(ex.id);
    }
    audio.sfx.playCorrect(combo.value);
  } else {
    combo.value = 0;
    if (!isCozyMode.value) {
      hearts.value = Math.max(0, hearts.value - 1);
      audio.sfx.playHeartLost();
    } else {
      audio.sfx.playWrong();
    }
    missedIds.value.add(ex.id);
    // Re-queue missed exercise at the end for retention mastery!
    queue.value.push({ kind: 'exercise', exercise: ex, isRetry: true });
  }
}

function checkCurrent() {
  const s = currentStep.value;
  if (!s) return;
  if (s.kind === 'concept') {
    audio.sfx.playClick();
    advanceStep();
    return;
  }
  const ok = evaluateExercise(s.exercise);
  handleAnswerOutcome(s.exercise, ok, s.isRetry);
}

function onMatchPairsDone(hadMistake: boolean) {
  const s = currentStep.value;
  if (!s || s.kind !== 'exercise') return;
  // Reward completion; if user mis-matched during pairing, record subtle miss note
  handleAnswerOutcome(s.exercise, !hadMistake, s.isRetry);
}

async function advanceStep() {
  if (!isCozyMode.value && hearts.value <= 0) {
    outOfHearts.value = true;
    return;
  }

  if (stepIndex.value + 1 < queue.value.length) {
    stepIndex.value += 1;
    resetInputState();
    return;
  }

  // Level finished!
  finished.value = true;
  audio.sfx.playLevelComplete();
  confetti({ particleCount: 95, spread: 75, origin: { y: 0.65 } });

  const accuracy =
    firstTryTotal.value > 0
      ? Math.min(1, Math.max(0.1, firstTryCorrect.value / firstTryTotal.value))
      : 1;

  submitResult.value = await apiRequest<SubmitLevelResult>(
    `/topics/${topicId.value}/levels/${levelId.value}/submit`,
    {
      method: 'POST',
      body: JSON.stringify({
        score: score.value,
        accuracy,
        max_combo: maxCombo.value,
        hearts_remaining: Math.max(1, hearts.value),
        missed_exercise_ids: Array.from(missedIds.value),
      }),
    },
  );

  if (auth.user && submitResult.value) {
    auth.user.total_xp = submitResult.value.user_total_xp;
    auth.user.current_streak = submitResult.value.current_streak;
    auth.user.longest_streak = submitResult.value.longest_streak;
    auth.user.hearts = submitResult.value.hearts;
    auth.user.weekly_active_days = submitResult.value.weekly_active_days;
    auth.user.weekly_streak_goal = submitResult.value.weekly_streak_goal;
    auth.user.streak_freezes_remaining = submitResult.value.streak_freezes_remaining;
  }
}

async function retryLevel() {
  audio.sfx.playClick();
  await auth.refillHearts();
  if (level.value) initLevelSession(level.value);
}

async function switchToCozyMode() {
  audio.sfx.playClick();
  try {
    const updated = await apiRequest<UserProfile>('/auth/me/preferences', {
      method: 'PATCH',
      body: JSON.stringify({ practice_mode: 'cozy' }),
    });
    auth.user = updated;
    hearts.value = 5;
    outOfHearts.value = false;
    await advanceStep();
  } catch {
    await retryLevel();
  }
}

async function triggerImageRetry() {
  if (!level.value) return;
  generatingImg.value = true;
  try {
    await topicsStore.generateLevelImage(topicId.value, level.value.id);
    const updated = topicsStore.currentTopic?.units
      .flatMap((u) => u.levels)
      .find((l) => l.id === level.value?.id);
    if (updated) level.value = updated;
  } finally {
    generatingImg.value = false;
  }
}

function handleLevelUpdated(payload: LevelUpdatePayload) {
  if (!level.value || payload.level_id !== level.value.id) return;
  level.value = {
    ...level.value,
    content_json: payload.content_json,
  };

  if (topicsStore.currentTopic) {
    for (const unit of topicsStore.currentTopic.units) {
      const target = unit.levels.find((l) => l.id === payload.level_id);
      if (target) {
        target.content_json = payload.content_json;
      }
    }
  }

  let currentStepUpdated = false;
  queue.value = queue.value.map((step, idx) => {
    if (step.kind === 'concept' && payload.target_kind === 'concept_card') {
      const updatedCard = payload.content_json.concept_cards.find(
        (c) => c.id === step.card.id,
      );
      if (updatedCard) {
        if (idx === stepIndex.value) currentStepUpdated = true;
        return { ...step, card: updatedCard };
      }
    } else if (step.kind === 'exercise' && payload.target_kind === 'exercise') {
      const updatedEx = payload.content_json.exercises.find(
        (e) => e.id === step.exercise.id,
      );
      if (updatedEx) {
        if (idx === stepIndex.value) currentStepUpdated = true;
        return { ...step, exercise: updatedEx };
      }
    }
    return step;
  });

  if (currentStepUpdated && !checked.value) {
    resetInputState();
  }
}
</script>

<template>
  <div class="min-h-screen flex flex-col bg-[#F5F8F6]">
    <!-- Top Gameplay HUD -->
    <header class="bg-white border-b-2 border-[#E2E8F0] px-4 py-3 sticky top-0 z-30">
      <div class="max-w-3xl mx-auto flex items-center gap-4">
        <button
          @click="audio.sfx.playClick(); router.push(returnTarget)"
          class="p-2 rounded-xl hover:bg-gray-100 text-gray-400 hover:text-gray-700 cursor-pointer"
          title="Exit level"
        >
          <X class="w-6 h-6" />
        </button>

        <div class="flex-1 h-4 rounded-full bg-gray-200 overflow-hidden">
          <div
            class="h-full rounded-full bg-[#10B981] transition-all duration-300"
            :style="{ width: progressPct + '%' }"
          />
        </div>

        <div
          v-if="combo >= 2"
          class="px-2.5 py-1 rounded-full bg-amber-100 text-amber-700 font-extrabold text-xs flex items-center gap-1 animate-bounce"
        >
          <Flame class="w-3.5 h-3.5 fill-amber-500 text-amber-500" />
          {{ combo }}x
        </div>

        <div
          v-if="isCozyMode"
          class="px-2.5 py-1 rounded-full bg-emerald-100 text-[#059669] font-extrabold text-xs flex items-center gap-1 shrink-0"
          title="Cozy Mode: Unlimited gentle retries! Switch to Challenge Mode in Settings."
        >
          <Sprout class="w-3.5 h-3.5" />
          <span class="hidden sm:inline">Cozy Mode</span>
        </div>
        <div v-else class="flex items-center gap-1.5 font-extrabold text-rose-500">
          <Heart class="w-5 h-5 fill-rose-500" />
          <span>{{ hearts }}</span>
        </div>
      </div>
    </header>

    <!-- Main Stage -->
    <main class="flex-1 max-w-3xl w-full mx-auto px-4 py-5 sm:py-8 pb-56 sm:pb-44">
      <!-- Out of Hearts Modal -->
      <div v-if="outOfHearts" class="card-chunky p-5 sm:p-8 text-center space-y-5 mt-4 sm:mt-8">
        <div class="flex justify-center">
          <SproutMascot mood="encouraging" :size="96" />
        </div>
        <h2 class="font-display text-3xl font-bold text-rose-600">Out of Hearts!</h2>
        <p class="text-gray-600 font-semibold max-w-md mx-auto">
          Mistakes are how memory grows stronger. Switch to Cozy Mode to keep going with unlimited gentle retries, or refill and try again!
        </p>
        <div class="flex flex-col sm:flex-row flex-wrap justify-center gap-3 pt-2">
          <button @click="switchToCozyMode" class="btn-3d btn-green px-6 py-3 text-sm">
            <Sprout class="w-4 h-4" />
            Switch to Cozy Mode (No Hearts)
          </button>
          <RouterLink :to="`/topics/${topicId}/review`" class="btn-3d btn-blue px-6 py-3 text-sm">
            <RotateCcw class="w-4 h-4" />
            Practice Mistakes
          </RouterLink>
          <button @click="retryLevel" class="btn-3d btn-white px-6 py-3 text-sm">
            Refill & Retry Level
          </button>
        </div>
      </div>

      <!-- Celebration Screen -->
      <div v-else-if="finished" class="card-chunky p-5 sm:p-8 text-center space-y-6 mt-4 sm:mt-6">
        <div class="flex justify-center">
          <SproutMascot mood="celebrating" :size="118" />
        </div>
        <div class="space-y-1">
          <h2 class="font-display text-2xl sm:text-3xl font-bold text-[#059669]">Level Complete!</h2>
          <p class="text-gray-500 font-bold">{{ level?.title }}</p>
        </div>

        <div v-if="submitResult" class="flex justify-center gap-2">
          <Star
            v-for="s in 3"
            :key="s"
            class="w-10 h-10"
            :class="s <= submitResult.stars ? 'fill-[#F59E0B] text-[#D97706]' : 'text-gray-200'"
          />
        </div>

        <div v-if="submitResult" class="grid grid-cols-3 gap-2 sm:gap-3 max-w-md mx-auto">
          <div class="p-3 sm:p-4 rounded-2xl bg-sky-50 border-2 border-sky-200">
            <div class="text-[11px] sm:text-xs font-extrabold uppercase text-sky-600">XP Earned</div>
            <div class="font-display text-xl sm:text-2xl font-bold text-sky-900">+{{ submitResult.xp_earned }}</div>
          </div>
          <div class="p-3 sm:p-4 rounded-2xl bg-amber-50 border-2 border-amber-200">
            <div class="text-[11px] sm:text-xs font-extrabold uppercase text-amber-600">Score</div>
            <div class="font-display text-xl sm:text-2xl font-bold text-amber-900">{{ submitResult.score_earned }}</div>
          </div>
          <div class="p-3 sm:p-4 rounded-2xl bg-orange-50 border-2 border-orange-200">
            <div class="text-[11px] sm:text-xs font-extrabold uppercase text-orange-600">Weekly Goal</div>
            <div class="font-display text-xl sm:text-2xl font-bold text-orange-900">
              {{ submitResult.weekly_active_days }}/{{ submitResult.weekly_streak_goal }}d
            </div>
          </div>
        </div>

        <div
          v-if="submitResult?.streak_freeze_used"
          class="max-w-md mx-auto px-4 py-2.5 rounded-2xl bg-sky-50 border-2 border-sky-200 text-xs font-extrabold text-sky-800"
        >
          ❄️ Auto Streak Freeze protected your {{ submitResult.current_streak }}-day streak after a busy day!
        </div>

        <div
          v-if="submitResult && submitResult.reward_newly_claimed && (submitResult.wood_reward > 0 || submitResult.stone_reward > 0 || submitResult.shield_reward > 0)"
          class="max-w-md mx-auto p-3.5 rounded-2xl bg-emerald-50 border-2 border-[#10B981]/40 text-sm font-extrabold text-[#065F46] flex flex-wrap items-center justify-center gap-3"
        >
          <span>🏝️ Island Rewards:</span>
          <span v-if="submitResult.wood_reward > 0">+{{ submitResult.wood_reward }} 🪵 Wood</span>
          <span v-if="submitResult.stone_reward > 0">+{{ submitResult.stone_reward }} 🪨 Stone</span>
          <span v-if="submitResult.shield_reward > 0">+{{ submitResult.shield_reward }} 🛡️ Shield</span>
          <span v-if="submitResult.unit_completed" class="px-2 py-0.5 rounded-full bg-emerald-200/80 text-xs">
            🏠 Unit House Built!
          </span>
        </div>

        <p v-if="submitResult && submitResult.queued_mistakes > 0" class="text-xs font-bold text-gray-500">
          {{ submitResult.queued_mistakes }} tricky question(s) added to your Spaced Review deck for lasting retention.
        </p>

        <div class="flex flex-wrap justify-center gap-3 pt-2">
          <button
            @click="audio.sfx.playClick(); router.push(returnTarget)"
            class="btn-3d btn-green px-8 py-3.5 text-sm"
          >
            {{ returnLabel }}
          </button>
          <button
            v-if="route.query.from !== 'island'"
            @click="audio.sfx.playClick(); router.push(`/topics/${topicId}/island`)"
            class="btn-3d btn-white px-6 py-3.5 text-sm"
          >
            🏝️ View on 3D Island
          </button>
        </div>
      </div>

      <!-- Active Step -->
      <div v-else-if="currentStep" class="space-y-6">
        <div
          v-if="currentStep.kind === 'exercise' && currentStep.isRetry"
          class="space-y-2"
        >
          <div class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-amber-100 text-amber-800 text-xs font-extrabold">
            <Sparkles class="w-3.5 h-3.5" />
            Let's master this one!
          </div>
          <div
            v-if="currentStep.exercise.hint && !checked"
            class="p-3.5 rounded-2xl bg-sky-50 border-2 border-sky-200 flex items-start gap-2.5 text-xs font-bold text-sky-900"
          >
            <Lightbulb class="w-4 h-4 text-sky-600 shrink-0 mt-0.5" />
            <div>
              <span class="uppercase tracking-wider text-[10px] font-extrabold text-sky-700 block">Helpful Hint</span>
              {{ currentStep.exercise.hint }}
            </div>
          </div>
        </div>

        <ConceptCardView
          v-if="currentStep.kind === 'concept'"
          :card="currentStep.card"
          :image-url="level?.image_url"
          :image-status="level?.image_status"
          :show-image-block="Boolean(level?.needs_image && stepIndex === 0)"
          :generating-image="generatingImg"
          :can-generate-image="auth.canUseAi"
          @generate-image="triggerImageRetry"
        />

        <template v-else>
          <MultipleChoiceEx
            v-if="currentStep.exercise.type === 'multiple_choice'"
            :exercise="currentStep.exercise"
            :selected-index="mcChoice"
            :checked="checked"
            @select="(i) => (mcChoice = i)"
          />

          <FillBlankEx
            v-else-if="currentStep.exercise.type === 'fill_blank'"
            :exercise="currentStep.exercise"
            :checked="checked"
            @update="(a) => (fillAnswers = a)"
          />

          <MatchPairsEx
            v-else-if="currentStep.exercise.type === 'match_pairs'"
            :exercise="currentStep.exercise"
            :checked="checked"
            @completed="onMatchPairsDone"
          />

          <OrderSequenceEx
            v-else-if="currentStep.exercise.type === 'order_sequence'"
            :exercise="currentStep.exercise"
            :checked="checked"
            @update="(items) => (orderedItems = items)"
          />

          <TrueFalseSpotEx
            v-else-if="currentStep.exercise.type === 'true_false_spot'"
            :exercise="currentStep.exercise"
            :selected="tfChoice"
            :checked="checked"
            @select="(v) => (tfChoice = v)"
          />

          <GuidedActivityEx
            v-else-if="currentStep.exercise.type === 'guided_activity'"
            :exercise="currentStep.exercise"
            :checked="checked"
            @ready-change="(p) => { guidedReady = p.canComplete; guidedConfidence = p.confidence; }"
          />
        </template>
      </div>
    </main>

    <!-- Bottom Action Bar (before check) -->
    <footer
      v-if="!finished && !outOfHearts && currentStep && !checked"
      class="fixed bottom-0 inset-x-0 bg-white border-t-2 border-[#E2E8F0] p-4 z-30"
    >
      <div class="max-w-3xl mx-auto flex justify-end">
        <button
          v-if="currentStep.kind === 'concept'"
          @click="checkCurrent"
          class="btn-3d btn-green px-8 py-3 text-sm w-full sm:w-auto"
        >
          Got It, Next
        </button>
        <button
          v-else-if="currentStep.exercise.type === 'guided_activity'"
          :disabled="!canCheck"
          @click="checkCurrent"
          class="btn-3d btn-green px-8 py-3 text-sm w-full sm:w-auto"
        >
          <CheckCircle2 class="w-4 h-4" />
          Done with Exercise
        </button>
        <button
          v-else-if="currentStep.exercise.type !== 'match_pairs'"
          :disabled="!canCheck"
          @click="checkCurrent"
          class="btn-3d btn-green px-8 py-3 text-sm w-full sm:w-auto"
        >
          Check Answer
        </button>
      </div>
    </footer>

    <!-- Instant Answer Explanation Banner -->
    <FeedbackBanner
      :visible="checked && !finished && !outOfHearts"
      :is-correct="lastCorrect"
      :cozy-mode="isCozyMode"
      :title="currentStep?.kind === 'exercise' && currentStep.exercise.type === 'guided_activity' ? 'Exercise Completed!' : undefined"
      :explanation="lastExplanation"
      :misconception-note="lastMisconception"
      @continue="advanceStep"
    />

    <!-- Floating Sprout AI Tutor Bubble -->
    <AiTutorBubble
      v-if="auth.canUseAi && level"
      :topic-id="topicId"
      :topic-title="topicTitle"
      :unit-title="unitTitle"
      :level-id="level.id"
      :level-title="level.title"
      :step-context="tutorStepContext"
      :bottom-offset-class="tutorBottomOffsetClass"
      @level-updated="handleLevelUpdated"
    />
  </div>
</template>
