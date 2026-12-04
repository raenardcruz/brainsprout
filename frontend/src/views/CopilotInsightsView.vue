<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { RouterLink } from 'vue-router';
import {
  GraduationCap,
  Flame,
  Target,
  CheckCircle2,
  CloudFog,
  AlertTriangle,
  Lightbulb,
  RotateCcw,
  Users,
  Shield,
  BookOpen,
} from 'lucide-vue-next';
import { apiRequest } from '../api/client';
import { useAuthStore } from '../stores/auth';
import { useAudioStore } from '../stores/audio';
import type { CopilotInsights, LearnerAgeBand, StudentSummary } from '../types';

const auth = useAuthStore();
const audio = useAudioStore();

const loading = ref(true);
const errorMsg = ref('');
const insights = ref<CopilotInsights | null>(null);
const learners = ref<StudentSummary[]>([]);
const selectedLearnerId = ref<string>('');

const canInspectStudents = computed(() => auth.canViewCopilot);

function ageBandLabel(band: LearnerAgeBand | string): string {
  switch (band) {
    case 'ages_6_8':
      return 'Ages 6–8';
    case 'ages_9_11':
      return 'Ages 9–11';
    case 'ages_12_14':
      return 'Ages 12–14';
    default:
      return 'General';
  }
}

function formatShieldHours(until: string | null): number {
  if (!until) return 0;
  const diff = new Date(until).getTime() - Date.now();
  return diff > 0 ? Math.ceil(diff / (1000 * 60 * 60)) : 0;
}

async function fetchInsights(userId?: string) {
  loading.value = true;
  errorMsg.value = '';
  try {
    const qs = userId ? `?user_id=${encodeURIComponent(userId)}` : '';
    insights.value = await apiRequest<CopilotInsights>(`/insights/copilot${qs}`);
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to load Co-Pilot insights';
  } finally {
    loading.value = false;
  }
}

onMounted(async () => {
  if (canInspectStudents.value) {
    try {
      learners.value = await apiRequest<StudentSummary[]>('/account/students');
      if (auth.user) selectedLearnerId.value = auth.user.id;
    } catch {
      // Ignore if student list fails; fall back to self
    }
  }
  await fetchInsights();
});

async function onSelectLearner() {
  audio.sfx.playClick();
  await fetchInsights(selectedLearnerId.value || undefined);
}
</script>

<template>
  <div class="max-w-5xl mx-auto px-4 py-6 sm:py-8 space-y-6">
    <!-- Header -->
    <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
      <div class="space-y-1">
        <div class="inline-flex items-center gap-1.5 px-3 py-1 rounded-full bg-purple-100 text-purple-800 text-xs font-extrabold uppercase tracking-wider">
          <GraduationCap class="w-4 h-4" />
          Parent & Teacher Co-Pilot
        </div>
        <h1 class="font-display text-2xl sm:text-3xl font-bold text-[#1E293B]">
          Learning Insights & Teaching Moments
        </h1>
        <p class="text-sm font-semibold text-gray-500">
          Spot recurring misconceptions, celebrate weekly consistency, and step in with a 2-minute real-world explanation.
        </p>
      </div>

      <div v-if="canInspectStudents && learners.length > 0" class="flex items-center gap-2 shrink-0">
        <Users class="w-4 h-4 text-gray-500" />
        <select
          v-model="selectedLearnerId"
          @change="onSelectLearner"
          class="px-3.5 py-2 rounded-2xl border-2 border-[#E2E8F0] bg-white font-bold text-xs sm:text-sm outline-none focus:border-[#8B5CF6]"
        >
          <option v-if="auth.user" :value="auth.user.id">
            My Own Progress ({{ auth.user.display_name }})
          </option>
          <option v-for="u in learners" :key="u.id" :value="u.id">
            {{ u.display_name }} (@{{ u.username }})
          </option>
        </select>
      </div>
    </div>

    <div v-if="loading" class="card-chunky p-10 text-center text-sm font-bold text-gray-500">
      Gathering learning patterns...
    </div>

    <div v-else-if="errorMsg" class="card-chunky p-6 bg-rose-50 border-rose-200 text-rose-700 font-bold text-sm">
      {{ errorMsg }}
    </div>

    <template v-else-if="insights">
      <!-- Learner Profile Banner & Summary Metrics -->
      <div class="grid grid-cols-2 lg:grid-cols-4 gap-3 sm:gap-4">
        <div class="card-chunky p-4 space-y-1">
          <div class="flex items-center gap-1.5 text-xs font-extrabold uppercase text-orange-600">
            <Flame class="w-4 h-4" />
            Weekly Consistency
          </div>
          <div class="font-display text-2xl font-bold text-[#1E293B]">
            {{ insights.weekly_active_days }} / {{ insights.weekly_streak_goal }} days
          </div>
          <div class="text-xs font-bold text-gray-500">
            ❄️ {{ insights.streak_freezes_remaining }} Auto-Freeze(s) ready
          </div>
        </div>

        <div class="card-chunky p-4 space-y-1">
          <div class="flex items-center gap-1.5 text-xs font-extrabold uppercase text-[#059669]">
            <Target class="w-4 h-4" />
            Avg First-Try Accuracy
          </div>
          <div class="font-display text-2xl font-bold text-[#1E293B]">
            {{ Math.round(insights.average_accuracy * 100) }}%
          </div>
          <div class="text-xs font-bold text-gray-500">
            {{ insights.practice_mode === 'cozy' ? '🌱 Cozy Mode' : '❤️ Challenge Mode' }} · {{ ageBandLabel(insights.learner_age_band) }}
          </div>
        </div>

        <div class="card-chunky p-4 space-y-1">
          <div class="flex items-center gap-1.5 text-xs font-extrabold uppercase text-sky-600">
            <CheckCircle2 class="w-4 h-4" />
            Levels Completed
          </div>
          <div class="font-display text-2xl font-bold text-[#1E293B]">
            {{ insights.total_levels_completed }}
          </div>
          <div class="text-xs font-bold text-gray-500">
            {{ insights.total_xp }} total XP earned
          </div>
        </div>

        <div class="card-chunky p-4 space-y-1">
          <div class="flex items-center gap-1.5 text-xs font-extrabold uppercase text-purple-600">
            <CloudFog class="w-4 h-4" />
            Foggy Units Due
          </div>
          <div class="font-display text-2xl font-bold text-[#1E293B]">
            {{ insights.active_fog_units }}
          </div>
          <div class="text-xs font-bold text-gray-500">
            Units ready for a quick recall refresh
          </div>
        </div>
      </div>

      <!-- 7-Day Consistency Strip -->
      <section class="card-chunky p-4 sm:p-6 space-y-4">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 class="font-display text-lg font-bold text-[#1E293B]">Last 7 Days Activity</h2>
            <p class="text-xs font-semibold text-gray-500">
              Goal: {{ insights.weekly_streak_goal }} active learning days per week (flexible for school & family schedules)
            </p>
          </div>
          <span
            class="px-3 py-1 rounded-full text-xs font-extrabold"
            :class="
              insights.weekly_active_days >= insights.weekly_streak_goal
                ? 'bg-emerald-100 text-[#059669]'
                : 'bg-amber-100 text-amber-800'
            "
          >
            {{
              insights.weekly_active_days >= insights.weekly_streak_goal
                ? '✓ Weekly Goal Met!'
                : `${insights.weekly_streak_goal - insights.weekly_active_days} more day(s) for goal`
            }}
          </span>
        </div>

        <div class="grid grid-cols-7 gap-2">
          <div
            v-for="day in insights.activity_days"
            :key="day.date"
            class="p-2.5 rounded-2xl border-2 text-center space-y-1 transition-all"
            :class="
              day.active
                ? 'border-[#10B981] bg-emerald-50/70'
                : 'border-[#E2E8F0] bg-slate-50/70 opacity-75'
            "
          >
            <div class="text-[11px] font-extrabold uppercase text-gray-500">{{ day.weekday }}</div>
            <div class="text-lg">{{ day.active ? '🌱' : '·' }}</div>
            <div class="text-[11px] font-extrabold" :class="day.active ? 'text-[#059669]' : 'text-gray-400'">
              {{ day.active ? `+${day.xp_earned} XP` : 'Rest' }}
            </div>
          </div>
        </div>
      </section>

      <!-- Tricky Concepts & Misconceptions -->
      <section class="card-chunky p-4 sm:p-6 space-y-4">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <h2 class="font-display text-lg font-bold text-[#1E293B]">
              2-Minute Teaching Moments (Tricky Concepts)
            </h2>
            <p class="text-xs font-semibold text-gray-500">
              Concepts {{ insights.display_name }} missed or marked tricky — talk through the misconception note together!
            </p>
          </div>
          <RouterLink
            v-if="insights.tricky_concepts.some((c) => c.due_now)"
            to="/review"
            @click="audio.sfx.playClick()"
            class="btn-3d btn-blue px-4 py-2 text-xs"
          >
            <RotateCcw class="w-3.5 h-3.5" />
            Practice Due Reviews
          </RouterLink>
        </div>

        <div
          v-if="insights.tricky_concepts.length === 0"
          class="p-6 rounded-2xl bg-emerald-50/70 border-2 border-emerald-200 text-center space-y-1"
        >
          <div class="font-display font-bold text-[#065F46]">No recurring tricky concepts yet!</div>
          <p class="text-xs font-semibold text-emerald-800">
            As {{ insights.display_name }} completes lessons and flags tricky guided activities, patterns will appear here.
          </p>
        </div>

        <div v-else class="space-y-3">
          <div
            v-for="item in insights.tricky_concepts"
            :key="item.mistake_id"
            class="p-4 rounded-2xl border-2 border-[#E2E8F0] bg-white space-y-3"
          >
            <div class="flex flex-wrap items-center justify-between gap-2">
              <div class="flex flex-wrap items-center gap-2 text-xs font-extrabold">
                <span class="px-2.5 py-0.5 rounded-full bg-slate-100 text-slate-700">
                  {{ item.topic_title }} · {{ item.level_title }}
                </span>
                <span class="px-2.5 py-0.5 rounded-full bg-rose-100 text-rose-700">
                  Missed {{ item.times_missed }}x
                </span>
                <span
                  v-if="item.due_now"
                  class="px-2.5 py-0.5 rounded-full bg-amber-100 text-amber-800"
                >
                  Due for review
                </span>
              </div>
              <RouterLink
                :to="`/topics/${item.topic_id}/review`"
                @click="audio.sfx.playClick()"
                class="text-xs font-extrabold text-[#0EA5E9] hover:underline"
              >
                Practice Together →
              </RouterLink>
            </div>

            <div class="font-bold text-sm text-[#1E293B]">{{ item.prompt }}</div>

            <div class="grid grid-cols-1 md:grid-cols-2 gap-2.5">
              <div
                v-if="item.misconception_note"
                class="p-3 rounded-xl bg-amber-50 border border-amber-200 text-xs font-semibold text-amber-900 flex items-start gap-2"
              >
                <AlertTriangle class="w-4 h-4 text-amber-600 shrink-0 mt-0.5" />
                <div>
                  <strong class="block uppercase text-[10px] tracking-wider text-amber-700">
                    Common Mix-Up
                  </strong>
                  {{ item.misconception_note }}
                </div>
              </div>
              <div
                v-if="item.explanation"
                class="p-3 rounded-xl bg-emerald-50 border border-emerald-200 text-xs font-semibold text-[#065F46] flex items-start gap-2"
              >
                <Lightbulb class="w-4 h-4 text-[#10B981] shrink-0 mt-0.5" />
                <div>
                  <strong class="block uppercase text-[10px] tracking-wider text-[#059669]">
                    2-Minute Explanation
                  </strong>
                  {{ item.explanation }}
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <!-- Per-Topic Breakdown -->
      <section class="card-chunky p-4 sm:p-6 space-y-4">
        <div class="flex items-center gap-2">
          <BookOpen class="w-5 h-5 text-[#10B981]" />
          <h2 class="font-display text-lg font-bold text-[#1E293B]">Progress by Topic</h2>
        </div>

        <div v-if="insights.topic_breakdown.length === 0" class="text-sm font-semibold text-gray-500">
          No enrolled topics yet.
        </div>

        <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-3">
          <div
            v-for="t in insights.topic_breakdown"
            :key="t.topic_id"
            class="p-4 rounded-2xl border-2 border-[#E2E8F0] bg-white space-y-2.5"
          >
            <div class="flex items-start justify-between gap-2">
              <div class="flex items-center gap-2 min-w-0">
                <span class="text-xl shrink-0">{{ t.icon_emoji }}</span>
                <div class="min-w-0">
                  <RouterLink
                    :to="`/topics/${t.topic_id}`"
                    class="font-display font-bold text-base text-[#1E293B] hover:text-[#059669] truncate block"
                  >
                    {{ t.title }}
                  </RouterLink>
                  <div class="flex flex-wrap items-center gap-1.5 text-[11px] font-bold text-gray-500">
                    <span class="px-2 py-0.5 rounded-full bg-purple-50 text-purple-700">
                      {{ ageBandLabel(t.age_band) }}
                    </span>
                    <span>{{ t.levels_completed }}/{{ t.total_levels }} levels</span>
                    <span>· {{ Math.round(t.avg_accuracy * 100) }}% acc</span>
                  </div>
                </div>
              </div>

              <span
                v-if="formatShieldHours(t.fog_shield_until) > 0"
                class="px-2 py-0.5 rounded-full bg-emerald-100 text-[#059669] text-[11px] font-extrabold shrink-0 inline-flex items-center gap-1"
              >
                <Shield class="w-3 h-3" />
                Paused {{ formatShieldHours(t.fog_shield_until) }}h
              </span>
              <span
                v-else-if="t.foggy_units > 0"
                class="px-2 py-0.5 rounded-full bg-purple-100 text-purple-700 text-[11px] font-extrabold shrink-0"
              >
                ☁️ {{ t.foggy_units }} foggy
              </span>
            </div>

            <div class="h-2 rounded-full bg-slate-100 overflow-hidden">
              <div
                class="h-full rounded-full bg-[#10B981]"
                :style="{
                  width: `${t.total_levels > 0 ? Math.round((t.levels_completed / t.total_levels) * 100) : 0}%`,
                }"
              />
            </div>

            <div class="flex items-center justify-between text-xs font-bold text-gray-500">
              <span>{{ t.tricky_count }} active tricky item(s)</span>
              <RouterLink :to="`/topics/${t.topic_id}/island`" class="text-[#0284C7] hover:underline">
                View 3D Island →
              </RouterLink>
            </div>
          </div>
        </div>
      </section>
    </template>
  </div>
</template>
