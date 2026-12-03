<script setup lang="ts">
import { X, Move, Trash2 } from 'lucide-vue-next';
import AssetPreview3D from './AssetPreview3D.vue';
import type { BiomeType, IslandStructureDto } from '../../types';

defineProps<{
  structure: IslandStructureDto;
  biome: BiomeType;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'move', structure: IslandStructureDto): void;
  (e: 'delete', id: string): void;
}>();
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4" @click.self="emit('close')">
    <div class="card-chunky w-full max-w-md p-5 space-y-4">
      <div class="flex items-start justify-between gap-3">
        <div>
          <div class="text-xs font-extrabold uppercase tracking-wider text-gray-500">🏛️ Island Landmark</div>
          <h3 class="font-display text-xl font-bold text-[#1E293B]">{{ structure.title }}</h3>
        </div>
        <button @click="emit('close')" class="p-1.5 rounded-xl hover:bg-gray-100 text-gray-400 cursor-pointer">
          <X class="w-5 h-5" />
        </button>
      </div>

      <AssetPreview3D
        :building-type="structure.building_type"
        :custom-model-url="structure.custom_model_url"
        :custom-model-scale="structure.custom_model_scale"
        :custom-model-y-offset="structure.custom_model_y_offset"
        :biome="biome"
        :title="structure.title"
      />

      <p v-if="structure.summary_content" class="text-sm font-semibold text-gray-600">
        {{ structure.summary_content }}
      </p>

      <div class="flex items-center justify-between gap-2 pt-2">
        <button @click="emit('delete', structure.id)" class="btn-3d btn-red px-4 py-2 text-xs">
          <Trash2 class="w-3.5 h-3.5" />
          Remove (+🪵{{ structure.wood_cost }} +🪨{{ structure.stone_cost }})
        </button>
        <button @click="emit('move', structure)" class="btn-3d btn-white px-4 py-2 text-xs">
          <Move class="w-3.5 h-3.5" />
          Move
        </button>
      </div>
    </div>
  </div>
</template>
