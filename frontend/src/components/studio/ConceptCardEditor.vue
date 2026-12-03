<script setup lang="ts">
import { ref } from 'vue';
import {
  ArrowDown,
  ArrowUp,
  Code2,
  Heading,
  Image as ImageIcon,
  MessageSquareQuote,
  Minus,
  Music,
  Plus,
  Text,
  Trash2,
  Video,
} from 'lucide-vue-next';
import MediaAttachmentView from '../blocks/MediaAttachmentView.vue';
import MediaPickerModal from './MediaPickerModal.vue';
import { useAudioStore } from '../../stores/audio';
import type { ConceptCard, ContentBlock } from '../../types';

const props = defineProps<{
  cards: ConceptCard[];
}>();

const emit = defineEmits<{
  (e: 'update:cards', value: ConceptCard[]): void;
}>();

const audio = useAudioStore();

const mediaPickerTarget = ref<{
  cardIndex: number;
  blockIndex: number;
  kind: 'image' | 'audio' | 'video';
} | null>(null);

function shortId(prefix: string): string {
  return `${prefix}_${Math.random().toString(36).slice(2, 9)}`;
}

function cloneCards(): ConceptCard[] {
  return props.cards.map((c) => ({
    ...c,
    blocks: (c.blocks ?? []).map((b) => ({ ...b })),
  }));
}

function commit(next: ConceptCard[]) {
  emit('update:cards', next);
}

function addCard() {
  audio.sfx.playClick();
  const next = cloneCards();
  next.push({
    id: shortId('card'),
    title: `Concept ${next.length + 1}`,
    body: 'Explain this concept clearly.',
    key_takeaway: 'Core takeaway for learners.',
    mnemonic: null,
    example: null,
    blocks: [
      {
        type: 'text',
        id: shortId('blk'),
        content: 'Explain this concept clearly.',
      },
    ],
  });
  commit(next);
}

function removeCard(idx: number) {
  audio.sfx.playClick();
  const next = cloneCards();
  next.splice(idx, 1);
  commit(next);
}

function moveCard(idx: number, dir: -1 | 1) {
  const target = idx + dir;
  if (target < 0 || target >= props.cards.length) return;
  audio.sfx.playClick();
  const next = cloneCards();
  [next[idx], next[target]] = [next[target], next[idx]];
  commit(next);
}

function updateCardField<K extends keyof ConceptCard>(
  cardIdx: number,
  field: K,
  value: ConceptCard[K],
) {
  const next = cloneCards();
  next[cardIdx][field] = value;
  commit(next);
}

function addBlock(cardIdx: number, blockType: ContentBlock['type']) {
  audio.sfx.playClick();
  const next = cloneCards();
  const blocks = next[cardIdx].blocks ?? [];
  const id = shortId('blk');

  let newBlock: ContentBlock;
  switch (blockType) {
    case 'heading':
      newBlock = { type: 'heading', id, text: 'Section Heading', level: 2 };
      break;
    case 'text':
      newBlock = { type: 'text', id, content: 'Write explanation paragraph here...' };
      break;
    case 'code':
      newBlock = {
        type: 'code',
        id,
        language: 'python',
        filename: 'example.py',
        code: 'print("Hello, BrainSprout!")',
        caption: '',
      };
      break;
    case 'image':
      newBlock = { type: 'image', id, url: '', alt: 'Concept illustration', caption: '' };
      break;
    case 'audio':
      newBlock = { type: 'audio', id, url: '', title: 'Audio Clip', caption: '' };
      break;
    case 'video':
      newBlock = { type: 'video', id, url: '', title: 'Video Walkthrough', caption: '', provider: null };
      break;
    case 'callout':
      newBlock = {
        type: 'callout',
        id,
        variant: 'tip',
        title: 'Tip',
        content: 'Remember this insight!',
      };
      break;
    case 'divider':
    default:
      newBlock = { type: 'divider', id };
      break;
  }

  blocks.push(newBlock);
  next[cardIdx].blocks = blocks;
  commit(next);
}

function removeBlock(cardIdx: number, blockIdx: number) {
  audio.sfx.playClick();
  const next = cloneCards();
  const blocks = next[cardIdx].blocks ?? [];
  blocks.splice(blockIdx, 1);
  next[cardIdx].blocks = blocks;
  commit(next);
}

function moveBlock(cardIdx: number, blockIdx: number, dir: -1 | 1) {
  const blocks = props.cards[cardIdx]?.blocks ?? [];
  const target = blockIdx + dir;
  if (target < 0 || target >= blocks.length) return;
  audio.sfx.playClick();
  const next = cloneCards();
  const arr = next[cardIdx].blocks ?? [];
  [arr[blockIdx], arr[target]] = [arr[target], arr[blockIdx]];
  next[cardIdx].blocks = arr;
  commit(next);
}

function updateBlock(cardIdx: number, blockIdx: number, patch: Record<string, unknown>) {
  const next = cloneCards();
  const blocks = next[cardIdx].blocks ?? [];
  const existing = blocks[blockIdx];
  if (!existing) return;
  blocks[blockIdx] = { ...existing, ...patch } as ContentBlock;
  // Sync primary text back to legacy body if card body is empty
  if (existing.type === 'text' && typeof patch.content === 'string' && !next[cardIdx].body.trim()) {
    next[cardIdx].body = patch.content;
  }
  next[cardIdx].blocks = blocks;
  commit(next);
}

function handleMediaPicked(payload: {
  url: string;
  media_type: 'image' | 'audio' | 'video';
  filename?: string;
}) {
  if (!mediaPickerTarget.value) return;
  const { cardIndex, blockIndex } = mediaPickerTarget.value;
  const block = props.cards[cardIndex]?.blocks?.[blockIndex];
  const patch: Record<string, unknown> = { url: payload.url };
  if (block && (block.type === 'audio' || block.type === 'video') && !block.title && payload.filename) {
    patch.title = payload.filename;
  }
  if (block && block.type === 'image' && !block.alt && payload.filename) {
    patch.alt = payload.filename;
  }
  updateBlock(cardIndex, blockIndex, patch);
  mediaPickerTarget.value = null;
}

const BLOCK_BUTTONS: { type: ContentBlock['type']; label: string; icon: unknown }[] = [
  { type: 'heading', label: 'Heading', icon: Heading },
  { type: 'text', label: 'Text', icon: Text },
  { type: 'code', label: 'Code', icon: Code2 },
  { type: 'image', label: 'Image', icon: ImageIcon },
  { type: 'audio', label: 'Audio', icon: Music },
  { type: 'video', label: 'Video', icon: Video },
  { type: 'callout', label: 'Callout', icon: MessageSquareQuote },
  { type: 'divider', label: 'Divider', icon: Minus },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex items-center justify-between gap-3">
      <div>
        <h3 class="font-display text-lg font-bold text-[#1E293B]">Concept Cards & Rich Blocks</h3>
        <p class="text-xs font-bold text-gray-500">
          Combine headings, paragraphs, code snippets, uploaded images/audio/video, and callouts.
        </p>
      </div>
      <button @click="addCard" class="btn-3d btn-green px-3.5 py-2 text-xs">
        <Plus class="w-4 h-4" />
        Add Concept Card
      </button>
    </div>

    <div
      v-if="cards.length === 0"
      class="card-chunky p-8 text-center border-dashed border-2 border-gray-300 bg-white/70"
    >
      <p class="text-sm font-bold text-gray-500 mb-3">
        No concept cards yet. Add one to start authoring rich lesson blocks!
      </p>
      <button @click="addCard" class="btn-3d btn-green px-4 py-2 text-xs">
        <Plus class="w-4 h-4" />
        Create First Concept Card
      </button>
    </div>

    <div
      v-for="(card, cIdx) in cards"
      :key="card.id"
      class="card-chunky p-4 sm:p-5 space-y-4 bg-white"
    >
      <!-- Card Header -->
      <div class="flex flex-wrap items-center justify-between gap-2 pb-3 border-b-2 border-[#E2E8F0]">
        <div class="flex items-center gap-2">
          <span class="px-2.5 py-1 rounded-xl bg-emerald-50 border border-emerald-200 text-xs font-extrabold text-[#059669]">
            Card {{ cIdx + 1 }}
          </span>
          <span class="font-display text-base font-bold text-[#1E293B]">
            {{ card.title || 'Untitled Concept' }}
          </span>
        </div>
        <div class="flex items-center gap-1.5">
          <button
            @click="moveCard(cIdx, -1)"
            :disabled="cIdx === 0"
            class="p-1.5 rounded-lg border border-gray-200 hover:bg-gray-50 disabled:opacity-40 cursor-pointer"
            title="Move card up"
          >
            <ArrowUp class="w-3.5 h-3.5" />
          </button>
          <button
            @click="moveCard(cIdx, 1)"
            :disabled="cIdx === cards.length - 1"
            class="p-1.5 rounded-lg border border-gray-200 hover:bg-gray-50 disabled:opacity-40 cursor-pointer"
            title="Move card down"
          >
            <ArrowDown class="w-3.5 h-3.5" />
          </button>
          <button
            @click="removeCard(cIdx)"
            class="p-1.5 rounded-lg border border-rose-200 text-rose-600 hover:bg-rose-50 cursor-pointer"
            title="Delete concept card"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      <!-- Core Card Metadata -->
      <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Card Title *
          </label>
          <input
            :value="card.title"
            @input="updateCardField(cIdx, 'title', ($event.target as HTMLInputElement).value)"
            type="text"
            class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-bold"
            placeholder="e.g. How Loops Work"
          />
        </div>
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Key Takeaway
          </label>
          <input
            :value="card.key_takeaway"
            @input="updateCardField(cIdx, 'key_takeaway', ($event.target as HTMLInputElement).value)"
            type="text"
            class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-semibold"
            placeholder="One crisp summary sentence"
          />
        </div>
      </div>

      <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Summary Text (Fallback Body)
          </label>
          <textarea
            :value="card.body"
            @input="updateCardField(cIdx, 'body', ($event.target as HTMLTextAreaElement).value)"
            rows="2"
            class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-semibold"
            placeholder="Short overview shown if no blocks are added"
          />
        </div>
        <div>
          <label class="block text-[11px] font-extrabold uppercase tracking-wide text-gray-500 mb-1">
            Memory Hook / Mnemonic (Optional)
          </label>
          <textarea
            :value="card.mnemonic ?? ''"
            @input="
              updateCardField(
                cIdx,
                'mnemonic',
                ($event.target as HTMLTextAreaElement).value || null,
              )
            "
            rows="2"
            class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-semibold"
            placeholder="Memorable analogy or acronym"
          />
        </div>
      </div>

      <!-- Rich Content Blocks -->
      <div class="space-y-2.5 pt-2">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="text-xs font-extrabold uppercase tracking-wide text-gray-500">
            Lesson Blocks ({{ (card.blocks ?? []).length }})
          </span>
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="btn in BLOCK_BUTTONS"
              :key="btn.type"
              @click="addBlock(cIdx, btn.type)"
              class="px-2.5 py-1 rounded-xl border-2 border-[#E2E8F0] hover:border-[#10B981] hover:bg-emerald-50 text-[11px] font-extrabold text-gray-700 inline-flex items-center gap-1 cursor-pointer transition-colors"
            >
              <component :is="btn.icon" class="w-3 h-3 text-[#10B981]" />
              + {{ btn.label }}
            </button>
          </div>
        </div>

        <div
          v-if="(card.blocks ?? []).length === 0"
          class="p-4 rounded-xl bg-slate-50 border border-dashed border-slate-300 text-center text-xs font-bold text-gray-400"
        >
          Click any "+ Block" button above to insert headings, rich text, code, images, audio, or video.
        </div>

        <div
          v-for="(block, bIdx) in card.blocks ?? []"
          :key="block.id"
          class="p-3.5 rounded-2xl border-2 border-[#E2E8F0] bg-[#F8FAFC] space-y-2.5"
        >
          <div class="flex items-center justify-between gap-2">
            <span class="px-2 py-0.5 rounded-lg bg-white border border-[#E2E8F0] text-[11px] font-extrabold uppercase text-slate-600">
              {{ bIdx + 1 }}. {{ block.type }}
            </span>
            <div class="flex items-center gap-1">
              <button
                @click="moveBlock(cIdx, bIdx, -1)"
                :disabled="bIdx === 0"
                class="p-1 rounded-lg bg-white border border-gray-200 disabled:opacity-40 cursor-pointer"
                title="Move block up"
              >
                <ArrowUp class="w-3 h-3" />
              </button>
              <button
                @click="moveBlock(cIdx, bIdx, 1)"
                :disabled="bIdx === (card.blocks?.length ?? 0) - 1"
                class="p-1 rounded-lg bg-white border border-gray-200 disabled:opacity-40 cursor-pointer"
                title="Move block down"
              >
                <ArrowDown class="w-3 h-3" />
              </button>
              <button
                @click="removeBlock(cIdx, bIdx)"
                class="p-1 rounded-lg bg-white border border-rose-200 text-rose-500 hover:bg-rose-50 cursor-pointer"
                title="Delete block"
              >
                <Trash2 class="w-3 h-3" />
              </button>
            </div>
          </div>

          <!-- Heading Block -->
          <div v-if="block.type === 'heading'" class="grid grid-cols-1 sm:grid-cols-4 gap-2">
            <select
              :value="block.level"
              @change="updateBlock(cIdx, bIdx, { level: Number(($event.target as HTMLSelectElement).value) })"
              class="px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-extrabold"
            >
              <option :value="1">H1 (Large)</option>
              <option :value="2">H2 (Section)</option>
              <option :value="3">H3 (Subheading)</option>
            </select>
            <input
              :value="block.text"
              @input="updateBlock(cIdx, bIdx, { text: ($event.target as HTMLInputElement).value })"
              type="text"
              placeholder="Heading text"
              class="sm:col-span-3 px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-sm font-bold"
            />
          </div>

          <!-- Text Block -->
          <div v-else-if="block.type === 'text'">
            <textarea
              :value="block.content"
              @input="updateBlock(cIdx, bIdx, { content: ($event.target as HTMLTextAreaElement).value })"
              rows="3"
              placeholder="Write explanation text (supports multiple paragraphs)..."
              class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-sm font-semibold"
            />
          </div>

          <!-- Code Block -->
          <div v-else-if="block.type === 'code'" class="space-y-2">
            <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
              <input
                :value="block.language"
                @input="updateBlock(cIdx, bIdx, { language: ($event.target as HTMLInputElement).value })"
                type="text"
                placeholder="Language (e.g. python, rust, js)"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold"
              />
              <input
                :value="block.filename ?? ''"
                @input="updateBlock(cIdx, bIdx, { filename: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Filename (optional)"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold"
              />
              <input
                :value="block.caption ?? ''"
                @input="updateBlock(cIdx, bIdx, { caption: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Caption (optional)"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold"
              />
            </div>
            <textarea
              :value="block.code"
              @input="updateBlock(cIdx, bIdx, { code: ($event.target as HTMLTextAreaElement).value })"
              rows="5"
              spellcheck="false"
              placeholder="// Paste or write code snippet..."
              class="w-full px-3 py-2.5 rounded-xl border-2 border-slate-700 bg-slate-900 text-emerald-300 font-mono text-xs leading-relaxed"
            />
          </div>

          <!-- Image Block -->
          <div v-else-if="block.type === 'image'" class="space-y-2">
            <div class="flex flex-wrap gap-2">
              <input
                :value="block.url"
                @input="updateBlock(cIdx, bIdx, { url: ($event.target as HTMLInputElement).value })"
                type="text"
                placeholder="Image URL or click Upload / Choose..."
                class="flex-1 min-w-[200px] px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold"
              />
              <button
                @click="mediaPickerTarget = { cardIndex: cIdx, blockIndex: bIdx, kind: 'image' }"
                class="btn-3d btn-green px-3 py-1.5 text-xs shrink-0"
              >
                <ImageIcon class="w-3.5 h-3.5" />
                Upload / Library
              </button>
            </div>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
              <input
                :value="block.alt ?? ''"
                @input="updateBlock(cIdx, bIdx, { alt: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Alt description"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-semibold"
              />
              <input
                :value="block.caption ?? ''"
                @input="updateBlock(cIdx, bIdx, { caption: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Image caption"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-semibold"
              />
            </div>
            <MediaAttachmentView
              v-if="block.url"
              :media="{ kind: 'image', url: block.url, alt: block.alt, caption: block.caption }"
            />
          </div>

          <!-- Audio Block -->
          <div v-else-if="block.type === 'audio'" class="space-y-2">
            <div class="flex flex-wrap gap-2">
              <input
                :value="block.url"
                @input="updateBlock(cIdx, bIdx, { url: ($event.target as HTMLInputElement).value })"
                type="text"
                placeholder="Audio URL or click Upload / Choose..."
                class="flex-1 min-w-[200px] px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold"
              />
              <button
                @click="mediaPickerTarget = { cardIndex: cIdx, blockIndex: bIdx, kind: 'audio' }"
                class="btn-3d btn-green px-3 py-1.5 text-xs shrink-0"
              >
                <Music class="w-3.5 h-3.5" />
                Upload / Library
              </button>
            </div>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
              <input
                :value="block.title ?? ''"
                @input="updateBlock(cIdx, bIdx, { title: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Audio title"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-semibold"
              />
              <input
                :value="block.caption ?? ''"
                @input="updateBlock(cIdx, bIdx, { caption: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Audio caption"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-semibold"
              />
            </div>
            <MediaAttachmentView
              v-if="block.url"
              :media="{ kind: 'audio', url: block.url, caption: block.caption }"
            />
          </div>

          <!-- Video Block -->
          <div v-else-if="block.type === 'video'" class="space-y-2">
            <div class="flex flex-wrap gap-2">
              <input
                :value="block.url"
                @input="updateBlock(cIdx, bIdx, { url: ($event.target as HTMLInputElement).value })"
                type="text"
                placeholder="Video URL (uploaded MP4/WebM or YouTube/Vimeo link)..."
                class="flex-1 min-w-[200px] px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold"
              />
              <button
                @click="mediaPickerTarget = { cardIndex: cIdx, blockIndex: bIdx, kind: 'video' }"
                class="btn-3d btn-green px-3 py-1.5 text-xs shrink-0"
              >
                <Video class="w-3.5 h-3.5" />
                Upload / Library
              </button>
            </div>
            <div class="grid grid-cols-1 sm:grid-cols-2 gap-2">
              <input
                :value="block.title ?? ''"
                @input="updateBlock(cIdx, bIdx, { title: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Video title"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-semibold"
              />
              <input
                :value="block.caption ?? ''"
                @input="updateBlock(cIdx, bIdx, { caption: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Video caption"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-semibold"
              />
            </div>
            <MediaAttachmentView
              v-if="block.url"
              :media="{ kind: 'video', url: block.url, caption: block.caption }"
            />
          </div>

          <!-- Callout Block -->
          <div v-else-if="block.type === 'callout'" class="space-y-2">
            <div class="grid grid-cols-1 sm:grid-cols-3 gap-2">
              <select
                :value="block.variant"
                @change="updateBlock(cIdx, bIdx, { variant: ($event.target as HTMLSelectElement).value })"
                class="px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-extrabold"
              >
                <option value="takeaway">🎯 Key Takeaway</option>
                <option value="tip">💡 Tip</option>
                <option value="mnemonic">🧠 Memory Hook</option>
                <option value="example">📝 Example</option>
                <option value="warning">⚠️ Warning</option>
              </select>
              <input
                :value="block.title ?? ''"
                @input="updateBlock(cIdx, bIdx, { title: ($event.target as HTMLInputElement).value || null })"
                type="text"
                placeholder="Callout title"
                class="sm:col-span-2 px-3 py-1.5 rounded-xl border-2 border-[#E2E8F0] bg-white text-xs font-bold"
              />
            </div>
            <textarea
              :value="block.content"
              @input="updateBlock(cIdx, bIdx, { content: ($event.target as HTMLTextAreaElement).value })"
              rows="2"
              placeholder="Callout message..."
              class="w-full px-3 py-2 rounded-xl border-2 border-[#E2E8F0] bg-white text-sm font-semibold"
            />
          </div>

          <!-- Divider Block -->
          <div v-else-if="block.type === 'divider'" class="py-1">
            <hr class="border-t-2 border-dashed border-gray-300" />
          </div>
        </div>
      </div>
    </div>

    <MediaPickerModal
      v-if="mediaPickerTarget"
      :media-kind="mediaPickerTarget.kind"
      @close="mediaPickerTarget = null"
      @select="handleMediaPicked"
    />
  </div>
</template>
