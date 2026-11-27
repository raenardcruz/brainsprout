<script setup lang="ts">
import { reactive, watch } from 'vue';
import A2uiNode from './A2uiNode.vue';
import { applyA2uiMessages, resolveActionContext, setPointer } from './engine';
import type { A2uiAction, A2uiMessage, A2uiSurfaceState, A2uiUserAction } from './types';

const props = defineProps<{
  messages: A2uiMessage[];
  disabled?: boolean;
}>();

const emit = defineEmits<{
  (e: 'action', payload: { userAction: A2uiUserAction; label: string }): void;
}>();

const surfaces = reactive<Record<string, A2uiSurfaceState>>({});

watch(
  () => props.messages,
  (msgs) => {
    for (const key of Object.keys(surfaces)) {
      delete surfaces[key];
    }
    if (msgs && msgs.length > 0) {
      applyA2uiMessages(surfaces, msgs);
    }
  },
  { immediate: true, deep: true },
);

function handleTrigger(
  surface: A2uiSurfaceState,
  componentId: string,
  action: A2uiAction,
  label: string,
) {
  if (action.name === 'set_data' && action.context) {
    const path = typeof action.context.path === 'string' ? action.context.path : '';
    if (path) {
      setPointer(surface.dataModel, path, action.context.value);
    }
    return;
  }

  if (action.name === 'toggle_data' && action.context) {
    const path = typeof action.context.path === 'string' ? action.context.path : '';
    if (path) {
      const resolved = resolveActionContext({ val: { '@path': path } }, surface.dataModel);
      setPointer(surface.dataModel, path, !Boolean(resolved.val));
    }
    return;
  }

  const userAction: A2uiUserAction = {
    name: action.name,
    surfaceId: surface.surfaceId,
    sourceComponentId: componentId,
    context: resolveActionContext(action.context, surface.dataModel),
  };

  emit('action', { userAction, label });
}
</script>

<template>
  <div class="space-y-3">
    <A2uiNode
      v-for="(surface, sid) in surfaces"
      :key="sid"
      :surface="surface"
      :component-id="
        surface.components[surface.rootId]
          ? surface.rootId
          : Object.keys(surface.components)[0] || ''
      "
      :disabled="disabled"
      @trigger="(cid, act, lbl) => handleTrigger(surface, cid, act, lbl)"
    />
  </div>
</template>
