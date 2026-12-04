<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import {
  AlertCircle,
  Code2,
  Maximize2,
  MessageCircleQuestion,
  Minimize2,
  RotateCcw,
  Send,
  X,
} from 'lucide-vue-next';
import SproutMascot from './SproutMascot.vue';
import A2uiSurface from '../a2ui/A2uiSurface.vue';
import { buildWelcomeSurface } from '../a2ui/engine';
import type { A2uiUserAction } from '../a2ui/types';
import { apiRequest } from '../api/client';
import { useAudioStore } from '../stores/audio';
import { useAuthStore } from '../stores/auth';
import type {
  AskTutorResponse,
  LevelUpdatePayload,
  TutorChatTurn,
  TutorStepContext,
} from '../types';

const props = withDefaults(
  defineProps<{
    topicId: string;
    topicTitle?: string;
    unitId?: string | null;
    unitTitle?: string | null;
    levelId?: string | null;
    levelTitle?: string | null;
    stepContext?: TutorStepContext | null;
    bottomOffsetClass?: string;
  }>(),
  {
    topicTitle: '',
    unitId: null,
    unitTitle: null,
    levelId: null,
    levelTitle: null,
    stepContext: null,
    bottomOffsetClass: 'bottom-5 sm:bottom-6',
  },
);

const emit = defineEmits<{
  (e: 'level-updated', payload: LevelUpdatePayload): void;
}>();

const audio = useAudioStore();
const auth = useAuthStore();

const isOpen = ref(false);
const expanded = ref(false);
const inspectA2ui = ref(false);
const loading = ref(false);
const unreadReply = ref(false);
const errorMsg = ref('');
const draft = ref('');
const turns = ref<TutorChatTurn[]>([]);
const messagesEl = ref<HTMLElement | null>(null);

const contextSubtitle = computed(() => {
  const parts: string[] = [];
  if (props.levelTitle) {
    parts.push(props.levelTitle);
  } else if (props.unitTitle) {
    parts.push(props.unitTitle);
  } else if (props.topicTitle) {
    parts.push(props.topicTitle);
  }
  if (props.stepContext?.label) {
    parts.push(props.stepContext.label);
  }
  return parts.join(' • ') || 'Topic Clarification';
});

const welcomeMessages = computed(() =>
  buildWelcomeSurface({
    topicTitle: props.topicTitle,
    levelTitle: props.levelTitle,
    stepContext: props.stepContext,
  }),
);

watch(
  [() => props.topicId, () => props.unitId, () => props.levelId],
  () => {
    turns.value = [];
    errorMsg.value = '';
    unreadReply.value = false;
  },
);

function scrollToBottom() {
  nextTick(() => {
    if (messagesEl.value) {
      messagesEl.value.scrollTo({
        top: messagesEl.value.scrollHeight,
        behavior: 'smooth',
      });
    }
  });
}

function toggleOpen() {
  audio.sfx.playClick();
  isOpen.value = !isOpen.value;
  if (isOpen.value) {
    unreadReply.value = false;
    scrollToBottom();
  }
}

function closeDrawer() {
  audio.sfx.playClick();
  isOpen.value = false;
}

function clearChat() {
  audio.sfx.playClick();
  turns.value = [];
  errorMsg.value = '';
}

function onKeydownGlobal(e: KeyboardEvent) {
  if (e.key === 'Escape' && isOpen.value) {
    closeDrawer();
  }
}

onMounted(() => {
  window.addEventListener('keydown', onKeydownGlobal);
});

onUnmounted(() => {
  window.removeEventListener('keydown', onKeydownGlobal);
});

async function submitQuestion(questionText: string, userAction?: A2uiUserAction) {
  if (!auth.canUseAi) return;
  const clean = questionText.trim();
  if ((!clean && !userAction) || loading.value) return;

  const displayLabel = clean || `Action: ${userAction?.name || 'Ask'}`;
  errorMsg.value = '';

  const priorHistory = turns.value.slice(-12).map((t) => ({
    role: t.role,
    content: t.text,
  }));

  turns.value.push({
    id: `u-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
    role: 'user',
    text: displayLabel,
    timestamp: Date.now(),
  });
  scrollToBottom();

  loading.value = true;
  try {
    const res = await apiRequest<AskTutorResponse>(`/topics/${props.topicId}/ask`, {
      method: 'POST',
      body: JSON.stringify({
        level_id: props.levelId || null,
        unit_id: props.unitId || null,
        step_kind: props.stepContext?.kind || 'topic',
        step_id: props.stepContext?.id || null,
        step_index: props.stepContext?.index ?? null,
        step_checked: props.stepContext?.checked ?? null,
        user_was_correct: props.stepContext?.wasCorrect ?? null,
        question: clean,
        history: priorHistory,
        user_action: userAction || null,
      }),
    });

    turns.value.push({
      id: `a-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      role: 'assistant',
      text: res.plain_summary,
      a2uiMessages: res.a2ui_messages,
      model: res.model,
      timestamp: Date.now(),
    });

    if (res.level_update) {
      emit('level-updated', res.level_update);
    }

    if (!isOpen.value) {
      unreadReply.value = true;
    }
    audio.sfx.playUnitReady();
    scrollToBottom();
  } catch (err: unknown) {
    errorMsg.value =
      err instanceof Error
        ? err.message
        : 'Could not reach Sprout AI right now. Please try again.';
    scrollToBottom();
  } finally {
    loading.value = false;
  }
}

function handleSendDraft() {
  if (!draft.value.trim() || loading.value) return;
  const q = draft.value;
  draft.value = '';
  audio.sfx.playClick();
  submitQuestion(q);
}

function handleComposerKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault();
    handleSendDraft();
  }
}

function onSurfaceAction(payload: { userAction: A2uiUserAction; label: string }) {
  const promptFromCtx =
    typeof payload.userAction.context?.prompt === 'string'
      ? payload.userAction.context.prompt.trim()
      : '';
  const question = promptFromCtx || payload.label || payload.userAction.name;
  submitQuestion(question, payload.userAction);
}
</script>

<template>
  <template v-if="auth.canUseAi">
  <!-- Closed State: Floating Sprout AI Avatar Bubble -->
  <div
    v-if="!isOpen"
    class="fixed right-4 sm:right-6 z-50 transition-all duration-200 group flex items-center gap-2.5"
    :class="bottomOffsetClass"
  >
    <div
      class="hidden sm:flex items-center px-3 py-1.5 rounded-full bg-white border-2 border-[#E2E8F0] shadow-md text-xs font-extrabold text-[#1E293B] opacity-0 group-hover:opacity-100 translate-x-1 group-hover:translate-x-0 transition-all pointer-events-none whitespace-nowrap"
    >
      Ask Sprout AI
    </div>

    <button
      type="button"
      @click="toggleOpen"
      aria-label="Ask Sprout AI for clarification"
      title="Ask Sprout AI"
      class="w-14 h-14 sm:w-16 sm:h-16 rounded-full bg-white border-2 border-[#0EA5E9] border-b-[5px] shadow-xl hover:scale-105 active:translate-y-0.5 cursor-pointer flex items-center justify-center relative transition-transform"
    >
      <SproutMascot :mood="loading ? 'thinking' : 'happy'" :size="48" />

      <span
        class="absolute -top-1.5 -right-1.5 w-7 h-7 rounded-full bg-[#0EA5E9] border-2 border-white text-white flex items-center justify-center shadow-sm"
      >
        <MessageCircleQuestion class="w-4 h-4" />
      </span>

      <span
        v-if="unreadReply"
        class="absolute -top-0.5 -left-0.5 w-3.5 h-3.5 rounded-full bg-[#10B981] border-2 border-white animate-ping"
      />
      <span
        v-if="unreadReply"
        class="absolute -top-0.5 -left-0.5 w-3.5 h-3.5 rounded-full bg-[#10B981] border-2 border-white"
      />
    </button>
  </div>

  <!-- Open State: Immersive A2UI Chat Drawer -->
  <section
    v-else
    class="fixed bottom-3 right-3 left-3 sm:left-auto sm:bottom-5 sm:right-5 z-50 bg-white rounded-3xl border-2 border-[#E2E8F0] shadow-2xl flex flex-col overflow-hidden transition-all duration-200"
    :class="
      expanded
        ? 'sm:w-[640px] h-[min(760px,calc(100dvh-2rem))] sm:h-[min(760px,calc(100vh-4rem))]'
        : 'sm:w-[450px] h-[min(640px,calc(100dvh-2rem))] sm:h-[min(640px,calc(100vh-5rem))]'
    "
    aria-label="Sprout AI Tutor"
  >
    <!-- Drawer Header -->
    <header class="px-4 py-3 bg-gradient-to-r from-sky-50 via-white to-[#ECFDF5] border-b-2 border-[#E2E8F0] flex items-center justify-between gap-2 shrink-0">
      <div class="flex items-center gap-2.5 min-w-0">
        <div class="w-11 h-11 rounded-2xl bg-white border-2 border-[#E2E8F0] flex items-center justify-center shrink-0">
          <SproutMascot :mood="loading ? 'thinking' : 'happy'" :size="36" />
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-1.5">
            <h2 class="font-display font-bold text-base text-[#1E293B] truncate">
              Ask Sprout AI
            </h2>
            <span class="px-1.5 py-0.5 rounded-md bg-sky-100 text-sky-700 text-[10px] font-extrabold uppercase tracking-wider shrink-0">
              A2UI
            </span>
          </div>
          <p class="text-[11px] font-bold text-gray-500 truncate">
            {{ contextSubtitle }}
          </p>
        </div>
      </div>

      <div class="flex items-center gap-1 shrink-0">
        <button
          v-if="turns.length > 0"
          type="button"
          @click="inspectA2ui = !inspectA2ui; audio.sfx.playClick()"
          class="p-2 rounded-xl transition-colors cursor-pointer"
          :class="inspectA2ui ? 'bg-sky-100 text-sky-700' : 'text-gray-400 hover:bg-gray-100 hover:text-gray-700'"
          title="Inspect A2UI JSON payload"
        >
          <Code2 class="w-4 h-4" />
        </button>

        <button
          type="button"
          @click="expanded = !expanded; audio.sfx.playClick()"
          class="hidden sm:inline-flex p-2 rounded-xl text-gray-400 hover:bg-gray-100 hover:text-gray-700 cursor-pointer"
          :title="expanded ? 'Compact view' : 'Expand view'"
        >
          <Minimize2 v-if="expanded" class="w-4 h-4" />
          <Maximize2 v-else class="w-4 h-4" />
        </button>

        <button
          v-if="turns.length > 0"
          type="button"
          @click="clearChat"
          class="p-2 rounded-xl text-gray-400 hover:bg-gray-100 hover:text-gray-700 cursor-pointer"
          title="Clear conversation"
        >
          <RotateCcw class="w-4 h-4" />
        </button>

        <button
          type="button"
          @click="closeDrawer"
          class="p-2 rounded-xl text-gray-400 hover:bg-gray-100 hover:text-gray-700 cursor-pointer"
          title="Close Sprout AI"
        >
          <X class="w-4 h-4" />
        </button>
      </div>
    </header>

    <!-- Scrollable A2UI Conversation Body -->
    <div ref="messagesEl" class="flex-1 overflow-y-auto p-4 space-y-4 bg-[#F5F8F6]">
      <!-- Stage-aware A2UI Welcome Surface -->
      <div v-if="turns.length === 0" class="space-y-2">
        <div class="flex items-center gap-2 text-xs font-extrabold text-gray-500">
          <SproutMascot mood="idle" :size="24" />
          <span>Sprout Tutor · Ready to clarify</span>
        </div>
        <A2uiSurface
          :messages="welcomeMessages"
          :disabled="loading"
          @action="onSurfaceAction"
        />
      </div>

      <!-- Conversation Turns -->
      <template v-for="turn in turns" :key="turn.id">
        <!-- User Bubble -->
        <div v-if="turn.role === 'user'" class="flex justify-end">
          <div class="max-w-[85%] rounded-2xl rounded-br-md bg-[#0EA5E9] text-white px-4 py-2.5 text-sm font-bold shadow-xs leading-relaxed">
            {{ turn.text }}
          </div>
        </div>

        <!-- Assistant A2UI Surface Turn -->
        <div v-else class="space-y-2">
          <div class="flex items-center justify-between gap-2">
            <div class="flex items-center gap-1.5 text-xs font-extrabold text-[#059669]">
              <SproutMascot mood="idle" :size="24" />
              <span>Sprout AI</span>
            </div>
            <span v-if="turn.model" class="text-[10px] font-bold text-gray-400">
              {{ turn.model }}
            </span>
          </div>

          <A2uiSurface
            v-if="turn.a2uiMessages && turn.a2uiMessages.length > 0"
            :messages="turn.a2uiMessages"
            :disabled="loading"
            @action="onSurfaceAction"
          />

          <div
            v-else
            class="rounded-2xl border-2 border-[#E2E8F0] bg-white p-3.5 text-sm font-semibold text-[#1E293B]"
          >
            {{ turn.text }}
          </div>

          <pre
            v-if="inspectA2ui && turn.a2uiMessages"
            class="p-3 rounded-2xl bg-slate-900 text-emerald-300 text-[11px] font-mono overflow-x-auto max-h-56"
          >{{ JSON.stringify(turn.a2uiMessages, null, 2) }}</pre>
        </div>
      </template>

      <!-- Thinking State -->
      <div
        v-if="loading"
        class="rounded-2xl border-2 border-sky-200 bg-white p-3.5 flex items-center gap-3"
      >
        <SproutMascot mood="thinking" :size="32" class="shrink-0" />
        <div class="space-y-1">
          <div class="text-xs font-extrabold text-sky-700">
            Sprout is crafting an interactive explanation...
          </div>
          <div class="flex items-center gap-1">
            <span class="w-2 h-2 rounded-full bg-[#0EA5E9] animate-bounce" />
            <span class="w-2 h-2 rounded-full bg-[#10B981] animate-bounce" style="animation-delay: 0.12s" />
            <span class="w-2 h-2 rounded-full bg-[#F59E0B] animate-bounce" style="animation-delay: 0.24s" />
          </div>
        </div>
      </div>

      <!-- Error State -->
      <div
        v-if="errorMsg"
        class="rounded-2xl border-2 border-rose-200 bg-rose-50 p-3 text-xs font-bold text-rose-700 flex items-start gap-2"
      >
        <AlertCircle class="w-4 h-4 shrink-0 mt-0.5" />
        <span>{{ errorMsg }}</span>
      </div>
    </div>

    <!-- Composer Footer -->
    <form
      @submit.prevent="handleSendDraft"
      class="p-3 bg-white border-t-2 border-[#E2E8F0] flex items-end gap-2 shrink-0"
    >
      <textarea
        v-model="draft"
        rows="1"
        :disabled="loading"
        @keydown="handleComposerKeydown"
        placeholder="Ask for clarification, an example, or a hint..."
        class="flex-1 resize-none px-3.5 py-2.5 rounded-2xl border-2 border-[#E2E8F0] bg-[#FAFBF8] focus:bg-white focus:border-[#0EA5E9] outline-none text-sm font-semibold leading-snug max-h-28"
      />
      <button
        type="submit"
        :disabled="loading || !draft.trim()"
        class="btn-3d btn-blue px-4 py-2.5 text-xs shrink-0"
        title="Send question"
      >
        <Send class="w-4 h-4" />
      </button>
    </form>
  </section>
  </template>
</template>
