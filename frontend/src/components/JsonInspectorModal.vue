<script setup lang="ts">
import { computed, ref } from 'vue';
import { X, Copy, Check, Download } from 'lucide-vue-next';

const props = defineProps<{
  open: boolean;
  title: string;
  data: unknown;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const copied = ref(false);
const formatted = computed(() => JSON.stringify(props.data, null, 2));

async function copyJson() {
  await navigator.clipboard.writeText(formatted.value);
  copied.value = true;
  setTimeout(() => (copied.value = false), 2000);
}

function downloadJson() {
  const blob = new Blob([formatted.value], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = `${props.title.toLowerCase().replace(/[^a-z0-9]+/g, '-')}.json`;
  a.click();
  URL.revokeObjectURL(url);
}
</script>

<template>
  <div v-if="open" class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4">
    <div class="card-chunky w-full max-w-3xl max-h-[85vh] flex flex-col overflow-hidden">
      <div class="p-4 border-b-2 border-[#E2E8F0] flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div class="flex items-center justify-between gap-2 min-w-0">
          <div class="min-w-0">
            <h3 class="font-display text-lg font-bold">Generated Course JSON</h3>
            <p class="text-xs font-bold text-gray-500 truncate">{{ title }}</p>
          </div>
          <button @click="emit('close')" class="sm:hidden p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer shrink-0">
            <X class="w-5 h-5" />
          </button>
        </div>
        <div class="flex items-center gap-2 shrink-0">
          <button @click="copyJson" class="btn-3d btn-white px-3 py-1.5 text-xs">
            <Check v-if="copied" class="w-3.5 h-3.5 text-[#10B981]" />
            <Copy v-else class="w-3.5 h-3.5" />
            {{ copied ? 'Copied' : 'Copy' }}
          </button>
          <button @click="downloadJson" class="btn-3d btn-blue px-3 py-1.5 text-xs">
            <Download class="w-3.5 h-3.5" />
            Download
          </button>
          <button @click="emit('close')" class="hidden sm:inline-flex p-2 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer">
            <X class="w-5 h-5" />
          </button>
        </div>
      </div>
      <pre class="flex-1 overflow-auto p-4 bg-[#1E293B] text-emerald-300 text-xs font-mono leading-relaxed">{{ formatted }}</pre>
    </div>
  </div>
</template>
