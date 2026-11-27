import { defineStore } from 'pinia';
import { ref } from 'vue';
import { apiRequest } from '../api/client';
import type {
  ActivityMode,
  MistakeReviewItem,
  PendingShareInvite,
  TopicDetail,
  TopicDocumentUploadInput,
  TopicSummary,
} from '../types';

export const useTopicsStore = defineStore('topics', () => {
  const topics = ref<TopicSummary[]>([]);
  const pendingInvites = ref<PendingShareInvite[]>([]);
  const dueMistakes = ref<MistakeReviewItem[]>([]);
  const currentTopic = ref<TopicDetail | null>(null);
  const loading = ref(false);

  async function fetchHomeData() {
    loading.value = true;
    try {
      const [t, inv, mistakes] = await Promise.all([
        apiRequest<TopicSummary[]>('/topics'),
        apiRequest<PendingShareInvite[]>('/shares/pending'),
        apiRequest<MistakeReviewItem[]>('/mistakes/due'),
      ]);
      topics.value = t;
      pendingInvites.value = inv;
      dueMistakes.value = mistakes;
    } finally {
      loading.value = false;
    }
  }

  async function createTopic(payload: {
    prompt: string;
    difficulty: string;
    learning_goal: string;
    units_count: number;
    activity_mode?: ActivityMode;
    documents?: TopicDocumentUploadInput[];
  }) {
    const created = await apiRequest<{ id: string }>('/topics', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
    await fetchHomeData();
    return created;
  }

  async function fetchTopic(id: string) {
    const detail = await apiRequest<TopicDetail>(`/topics/${id}`);
    currentTopic.value = detail;
    return detail;
  }

  async function deleteOrLeaveTopic(id: string) {
    await apiRequest(`/topics/${id}`, { method: 'DELETE' });
    topics.value = topics.value.filter((t) => t.id !== id);
  }

  async function retryUnit(topicId: string, unitId: string) {
    await apiRequest(`/topics/${topicId}/units/${unitId}/retry`, {
      method: 'POST',
    });
    await fetchTopic(topicId);
  }

  async function generateLevelImage(topicId: string, levelId: string) {
    await apiRequest(`/topics/${topicId}/levels/${levelId}/generate-image`, {
      method: 'POST',
    });
    await fetchTopic(topicId);
  }

  async function acceptInvite(shareId: string) {
    const res = await apiRequest<{ topic_id: string }>(`/shares/${shareId}/accept`, {
      method: 'POST',
    });
    await fetchHomeData();
    return res.topic_id;
  }

  return {
    topics,
    pendingInvites,
    dueMistakes,
    currentTopic,
    loading,
    fetchHomeData,
    createTopic,
    fetchTopic,
    deleteOrLeaveTopic,
    retryUnit,
    generateLevelImage,
    acceptInvite,
  };
});
