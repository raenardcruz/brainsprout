<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Upload, FolderOpen, Link2, X, Trash2, Check, Image, Music, Video } from 'lucide-vue-next';
import { apiRequest, apiUpload } from '../../api/client';
import { useAudioStore } from '../../stores/audio';
import type { MediaAssetDto } from '../../types';

const props = defineProps<{
  mediaKind: 'image' | 'audio' | 'video';
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'select', payload: { url: string; media_type: 'image' | 'audio' | 'video'; filename?: string }): void;
}>();

const audio = useAudioStore();

const tab = ref<'upload' | 'library' | 'url'>('upload');
const assets = ref<MediaAssetDto[]>([]);
const loadingLibrary = ref(false);
const uploading = ref(false);
const errorMsg = ref('');
const externalUrl = ref('');

const kindMeta = computed(() => {
  switch (props.mediaKind) {
    case 'audio':
      return {
        label: 'Audio',
        accept: 'audio/*,.mp3,.wav,.ogg,.m4a',
        maxLabel: '25 MB',
        hint: 'MP3, WAV, OGG, or M4A up to 25 MB',
        urlPlaceholder: 'https://example.com/pronunciation.mp3',
      };
    case 'video':
      return {
        label: 'Video',
        accept: 'video/*,.mp4,.webm,.mov',
        maxLabel: '100 MB',
        hint: 'MP4, WebM, or MOV up to 100 MB',
        urlPlaceholder: 'https://www.youtube.com/watch?v=... or https://.../clip.mp4',
      };
    default:
      return {
        label: 'Image',
        accept: 'image/*,.png,.jpg,.jpeg,.webp,.gif,.svg',
        maxLabel: '10 MB',
        hint: 'PNG, JPG, WebP, GIF, or SVG up to 10 MB',
        urlPlaceholder: 'https://example.com/diagram.png',
      };
  }
});

const filteredAssets = computed(() =>
  assets.value.filter((a) => a.media_type === props.mediaKind),
);

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

async function fetchAssets() {
  loadingLibrary.value = true;
  errorMsg.value = '';
  try {
    assets.value = await apiRequest<MediaAssetDto[]>('/media');
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Failed to load media library';
  } finally {
    loadingLibrary.value = false;
  }
}

onMounted(() => {
  void fetchAssets();
});

async function handleFileChange(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  uploading.value = true;
  errorMsg.value = '';
  try {
    const fd = new FormData();
    fd.append('file', file);
    const created = await apiUpload<MediaAssetDto>('/media/upload', fd);
    assets.value = [created, ...assets.value];
    audio.sfx.playUnitReady();
    emit('select', {
      url: created.url,
      media_type: created.media_type,
      filename: created.original_filename,
    });
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Upload failed';
  } finally {
    uploading.value = false;
    input.value = '';
  }
}

function pickAsset(asset: MediaAssetDto) {
  audio.sfx.playClick();
  emit('select', {
    url: asset.url,
    media_type: asset.media_type,
    filename: asset.original_filename,
  });
}

async function removeAsset(asset: MediaAssetDto) {
  errorMsg.value = '';
  try {
    await apiRequest(`/media/${asset.id}`, { method: 'DELETE' });
    assets.value = assets.value.filter((a) => a.id !== asset.id);
    audio.sfx.playClick();
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : 'Could not delete asset';
  }
}

function submitExternalUrl() {
  const clean = externalUrl.value.trim();
  if (!clean) return;
  audio.sfx.playClick();
  emit('select', {
    url: clean,
    media_type: props.mediaKind,
  });
}
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4" @click.self="emit('close')">
    <div class="card-chunky w-full max-w-2xl max-h-[86vh] flex flex-col overflow-hidden">
      <!-- Header -->
      <div class="p-4 sm:p-5 border-b-2 border-[#E2E8F0] flex items-center justify-between gap-3">
        <div class="flex items-center gap-2.5">
          <div class="w-9 h-9 rounded-xl bg-emerald-50 border-2 border-emerald-200 flex items-center justify-center text-[#059669]">
            <Image v-if="mediaKind === 'image'" class="w-5 h-5" />
            <Music v-else-if="mediaKind === 'audio'" class="w-5 h-5" />
            <Video v-else class="w-5 h-5" />
          </div>
          <div>
            <h2 class="font-display text-lg font-bold text-[#1E293B]">
              Attach {{ kindMeta.label }}
            </h2>
            <p class="text-xs font-bold text-gray-500">{{ kindMeta.hint }}</p>
          </div>
        </div>
        <button @click="emit('close')" class="p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer">
          <X class="w-5 h-5" />
        </button>
      </div>

      <!-- Tabs -->
      <div class="px-4 sm:px-5 pt-3 border-b-2 border-[#E2E8F0] bg-[#F8FAFC] flex gap-2">
        <button
          @click="tab = 'upload'"
          class="px-3.5 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer inline-flex items-center gap-1.5"
          :class="tab === 'upload' ? 'bg-white border-[#E2E8F0] text-[#059669]' : 'bg-transparent border-transparent text-gray-500'"
        >
          <Upload class="w-3.5 h-3.5" />
          Upload File
        </button>
        <button
          @click="tab = 'library'"
          class="px-3.5 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer inline-flex items-center gap-1.5"
          :class="tab === 'library' ? 'bg-white border-[#E2E8F0] text-[#059669]' : 'bg-transparent border-transparent text-gray-500'"
        >
          <FolderOpen class="w-3.5 h-3.5" />
          My {{ kindMeta.label }} Library ({{ filteredAssets.length }})
        </button>
        <button
          @click="tab = 'url'"
          class="px-3.5 py-2 rounded-t-xl text-xs font-extrabold border-2 border-b-0 cursor-pointer inline-flex items-center gap-1.5"
          :class="tab === 'url' ? 'bg-white border-[#E2E8F0] text-[#059669]' : 'bg-transparent border-transparent text-gray-500'"
        >
          <Link2 class="w-3.5 h-3.5" />
          External URL
        </button>
      </div>

      <!-- Body -->
      <div class="p-5 overflow-y-auto space-y-4">
        <div v-if="errorMsg" class="p-3 rounded-xl bg-rose-50 border-2 border-rose-200 text-xs font-bold text-rose-700">
          {{ errorMsg }}
        </div>

        <!-- Upload Tab -->
        <div v-if="tab === 'upload'" class="space-y-3">
          <label
            class="flex flex-col items-center justify-center p-8 rounded-2xl border-2 border-dashed border-emerald-300 bg-emerald-50/40 hover:bg-emerald-50 cursor-pointer transition-colors text-center"
          >
            <Upload class="w-9 h-9 text-[#10B981] mb-2" />
            <div class="font-display text-base font-bold text-[#1E293B]">
              {{ uploading ? `Uploading ${kindMeta.label}...` : `Choose a ${kindMeta.label} File` }}
            </div>
            <div class="text-xs font-bold text-gray-500 mt-1">{{ kindMeta.hint }}</div>
            <input
              type="file"
              :accept="kindMeta.accept"
              :disabled="uploading"
              @change="handleFileChange"
              class="hidden"
            />
          </label>
        </div>

        <!-- Library Tab -->
        <div v-else-if="tab === 'library'" class="space-y-3">
          <div v-if="loadingLibrary" class="text-center py-8 text-xs font-bold text-gray-400">
            Loading your uploaded {{ mediaKind }}s...
          </div>
          <div v-else-if="filteredAssets.length === 0" class="text-center py-8 text-xs font-bold text-gray-400">
            No uploaded {{ mediaKind }}s yet. Use "Upload File" to add one!
          </div>
          <div v-else class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div
              v-for="asset in filteredAssets"
              :key="asset.id"
              class="p-3 rounded-2xl border-2 border-[#E2E8F0] bg-white hover:border-emerald-300 transition-colors flex flex-col justify-between gap-2"
            >
              <div class="flex items-start gap-2.5">
                <img
                  v-if="asset.media_type === 'image'"
                  :src="asset.url"
                  :alt="asset.original_filename"
                  class="w-14 h-14 rounded-xl object-cover border border-[#E2E8F0] shrink-0 bg-slate-50"
                />
                <div
                  v-else
                  class="w-12 h-12 rounded-xl bg-slate-100 border border-[#E2E8F0] flex items-center justify-center shrink-0 text-slate-600"
                >
                  <Music v-if="asset.media_type === 'audio'" class="w-5 h-5" />
                  <Video v-else class="w-5 h-5" />
                </div>
                <div class="min-w-0 flex-1">
                  <div class="text-xs font-extrabold text-[#1E293B] truncate" :title="asset.original_filename">
                    {{ asset.original_filename }}
                  </div>
                  <div class="text-[11px] font-bold text-gray-400 mt-0.5">
                    {{ formatSize(asset.size_bytes) }}
                  </div>
                </div>
              </div>

              <audio
                v-if="asset.media_type === 'audio'"
                :src="asset.url"
                controls
                preload="metadata"
                class="w-full h-8"
              />

              <div class="flex items-center justify-between gap-2 pt-1">
                <button
                  @click="removeAsset(asset)"
                  class="p-1.5 rounded-lg border border-rose-200 text-rose-500 hover:bg-rose-50 cursor-pointer"
                  title="Delete from library"
                >
                  <Trash2 class="w-3.5 h-3.5" />
                </button>
                <button
                  @click="pickAsset(asset)"
                  class="btn-3d btn-green px-3 py-1.5 text-xs"
                >
                  <Check class="w-3.5 h-3.5" />
                  Use {{ kindMeta.label }}
                </button>
              </div>
            </div>
          </div>
        </div>

        <!-- External URL Tab -->
        <div v-else class="space-y-3">
          <label class="block text-xs font-extrabold text-gray-600 uppercase tracking-wide">
            {{ kindMeta.label }} URL
          </label>
          <input
            v-model="externalUrl"
            type="url"
            :placeholder="kindMeta.urlPlaceholder"
            class="w-full px-3.5 py-2.5 rounded-xl border-2 border-[#E2E8F0] focus:border-[#10B981] outline-none text-sm font-semibold"
          />
          <p v-if="mediaKind === 'video'" class="text-xs font-semibold text-gray-500">
            Supports direct `.mp4` / `.webm` links as well as YouTube and Vimeo URLs.
          </p>
          <div class="flex justify-end">
            <button
              @click="submitExternalUrl"
              :disabled="!externalUrl.trim()"
              class="btn-3d btn-green px-4 py-2 text-xs"
            >
              Insert URL
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
