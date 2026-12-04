import { defineStore } from 'pinia';
import { ref } from 'vue';
import { apiRequest } from '../api/client';
import type {
  ActivityMode,
  GenerationJobSnapshot,
  LearnerAgeBand,
  MistakeReviewItem,
  PendingShareInvite,
  PublicLibraryResponse,
  SuggestTopicImprovementResponse,
  TopicDetail,
  TopicDocumentUploadInput,
  TopicEditProposal,
  TopicSummary,
  ApplyTopicImprovementResponse,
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
    age_band?: LearnerAgeBand;
    tags?: string[];
    is_public?: boolean;
    documents?: TopicDocumentUploadInput[];
  }) {
    const created = await apiRequest<{ id: string }>('/topics', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
    await fetchHomeData();
    return created;
  }

  async function startTopicGenerationJob(payload: {
    prompt: string;
    difficulty: string;
    learning_goal: string;
    units_count: number;
    activity_mode?: ActivityMode;
    age_band?: LearnerAgeBand;
    tags?: string[];
    is_public?: boolean;
    documents?: TopicDocumentUploadInput[];
  }) {
    return apiRequest<GenerationJobSnapshot>('/topics/jobs', {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  }

  async function getTopicGenerationJob(jobId: string) {
    return apiRequest<GenerationJobSnapshot>(`/topics/jobs/${jobId}`);
  }

  async function updateTopicTags(topicId: string, tags: string[]) {
    const res = await apiRequest<{ tags: string[] }>(`/topics/${topicId}/tags`, {
      method: 'PUT',
      body: JSON.stringify({ tags }),
    });
    if (currentTopic.value?.id === topicId) {
      currentTopic.value.tags = res.tags;
    }
    const item = topics.value.find((t) => t.id === topicId);
    if (item) {
      item.tags = res.tags;
    }
    return res.tags;
  }

  async function publishTopic(topicId: string, visibilityOrPublic: 'private' | 'account' | 'public' | boolean) {
    const visibility =
      typeof visibilityOrPublic === 'boolean'
        ? visibilityOrPublic
          ? 'public'
          : 'private'
        : visibilityOrPublic;
    const res = await apiRequest<{ is_public: boolean; visibility: 'private' | 'account' | 'public'; published_at: string | null }>(
      `/topics/${topicId}/publish`,
      {
        method: 'POST',
        body: JSON.stringify({ visibility, is_public: visibility === 'public' }),
      },
    );
    if (currentTopic.value?.id === topicId) {
      currentTopic.value.is_public = res.is_public;
      currentTopic.value.visibility = res.visibility;
      currentTopic.value.published_at = res.published_at;
    }
    const item = topics.value.find((t) => t.id === topicId);
    if (item) {
      item.is_public = res.is_public;
      item.visibility = res.visibility;
      item.published_at = res.published_at;
    }
    return res;
  }

  async function fetchPublicLibrary(params?: { q?: string; tag?: string; difficulty?: string; scope?: 'all' | 'account' | 'public' }) {
    const sp = new URLSearchParams();
    if (params?.q?.trim()) sp.set('q', params.q.trim());
    if (params?.tag?.trim()) sp.set('tag', params.tag.trim());
    if (params?.difficulty && params.difficulty !== 'all') sp.set('difficulty', params.difficulty);
    if (params?.scope && params.scope !== 'all') sp.set('scope', params.scope);
    const qs = sp.toString();
    return apiRequest<PublicLibraryResponse>(`/library${qs ? `?${qs}` : ''}`);
  }

  async function enrollFromLibrary(topicId: string) {
    const res = await apiRequest<{ ok: boolean; topic_id: string }>(`/library/${topicId}/enroll`, {
      method: 'POST',
    });
    await fetchHomeData();
    return res;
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

  async function suggestTopicImprovement(
    topicId: string,
    payload: {
      prompt: string;
      history?: { role: string; content: string }[];
      previous_proposal?: TopicEditProposal | null;
    },
  ) {
    return apiRequest<SuggestTopicImprovementResponse>(`/topics/${topicId}/improve/suggest`, {
      method: 'POST',
      body: JSON.stringify(payload),
    });
  }

  async function applyTopicImprovement(topicId: string, proposal: TopicEditProposal) {
    const res = await apiRequest<ApplyTopicImprovementResponse>(`/topics/${topicId}/improve/apply`, {
      method: 'POST',
      body: JSON.stringify({ proposal }),
    });
    await fetchTopic(topicId);
    return res;
  }

  return {
    topics,
    pendingInvites,
    dueMistakes,
    currentTopic,
    loading,
    fetchHomeData,
    createTopic,
    startTopicGenerationJob,
    getTopicGenerationJob,
    updateTopicTags,
    publishTopic,
    fetchPublicLibrary,
    enrollFromLibrary,
    fetchTopic,
    deleteOrLeaveTopic,
    retryUnit,
    generateLevelImage,
    acceptInvite,
    suggestTopicImprovement,
    applyTopicImprovement,
  };
});
