import { defineStore } from 'pinia';
import { ref } from 'vue';
import { apiRequest } from '../api/client';
import type { AiModel, AppSettings, DiscoveredModel } from '../types';

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref<AppSettings | null>(null);
  const models = ref<AiModel[]>([]);
  const loading = ref(false);

  async function fetchAll() {
    loading.value = true;
    try {
      const [s, m] = await Promise.all([
        apiRequest<AppSettings>('/settings'),
        apiRequest<AiModel[]>('/models'),
      ]);
      settings.value = s;
      models.value = m;
    } finally {
      loading.value = false;
    }
  }

  async function updateSettings(payload: Record<string, unknown>) {
    settings.value = await apiRequest<AppSettings>('/settings', {
      method: 'PUT',
      body: JSON.stringify(payload),
    });
  }

  async function testGemini(api_key?: string, model_id?: string) {
    return apiRequest<{ ok: boolean; model: string; reply: string }>('/settings/test-gemini', {
      method: 'POST',
      body: JSON.stringify({ api_key: api_key || undefined, model_id: model_id || undefined }),
    });
  }

  async function testR2(payload: {
    r2_account_id?: string;
    r2_bucket_name?: string;
    r2_access_key_id?: string;
    r2_secret_access_key?: string;
  }) {
    return apiRequest<{ ok: boolean; message: string }>('/settings/test-r2', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  }

  async function addModel(payload: {
    model_id: string;
    display_name: string;
    model_type: 'text' | 'image';
    notes: string;
  }) {
    const created = await apiRequest<AiModel>('/models', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
    models.value.push(created);
    return created;
  }

  async function updateModel(
    id: string,
    payload: Partial<{
      model_id: string;
      display_name: string;
      model_type: 'text' | 'image';
      notes: string;
    }>,
  ) {
    const updated = await apiRequest<AiModel>(`/models/${id}`, {
      method: 'PATCH',
      body: JSON.stringify(payload),
    });
    const idx = models.value.findIndex((m) => m.id === id);
    if (idx !== -1) models.value[idx] = updated;
    await fetchAll();
    return updated;
  }

  async function deleteModel(id: string) {
    await apiRequest(`/models/${id}`, { method: 'DELETE' });
    models.value = models.value.filter((m) => m.id !== id);
  }

  async function discoverModels() {
    return apiRequest<DiscoveredModel[]>('/models/discover', { method: 'POST' });
  }

  return {
    settings,
    models,
    loading,
    fetchAll,
    updateSettings,
    testGemini,
    testR2,
    addModel,
    updateModel,
    deleteModel,
    discoverModels,
  };
});
