import { createRouter, createWebHistory } from 'vue-router';
import { useAuthStore } from '../stores/auth';

import AuthView from '../views/AuthView.vue';
import HomeView from '../views/HomeView.vue';
import TopicPathView from '../views/TopicPathView.vue';
import LevelPlayerView from '../views/LevelPlayerView.vue';
import MistakeReviewView from '../views/MistakeReviewView.vue';
import ShareAcceptView from '../views/ShareAcceptView.vue';
import SettingsView from '../views/SettingsView.vue';
import LibraryView from '../views/LibraryView.vue';
import ArchipelagoView from '../views/ArchipelagoView.vue';
import LessonStudioView from '../views/LessonStudioView.vue';
import { useAudioStore } from '../stores/audio';

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/auth', name: 'auth', component: AuthView, meta: { public: true } },
    { path: '/', name: 'home', component: HomeView },
    { path: '/library', name: 'library', component: LibraryView },
    { path: '/archipelago', name: 'archipelago', component: ArchipelagoView },
    { path: '/studio/new', name: 'studio-new', component: LessonStudioView },
    { path: '/topics/:id', name: 'topic', component: TopicPathView },
    { path: '/topics/:id/island', name: 'topic-island', component: ArchipelagoView },
    { path: '/topics/:id/edit', name: 'topic-edit', component: LessonStudioView },
    { path: '/topics/:id/play/:levelId', name: 'play', component: LevelPlayerView },
    { path: '/topics/:id/review', name: 'topic-review', component: MistakeReviewView },
    { path: '/review', name: 'global-review', component: MistakeReviewView },
    { path: '/share/:code', name: 'share-accept', component: ShareAcceptView },
    { path: '/settings', name: 'settings', component: SettingsView },
  ],
});

router.beforeEach(async (to) => {
  const auth = useAuthStore();
  if (!auth.initialized) {
    await auth.fetchMe();
  }

  if (!to.meta.public && !auth.user) {
    return { path: '/auth', query: { redirect: to.fullPath } };
  }

  if (to.path === '/auth' && auth.user) {
    return (to.query.redirect as string) || '/';
  }
});

router.afterEach((to) => {
  const audio = useAudioStore();
  const inIsland = to.name === 'archipelago' || to.name === 'topic-island';
  if (inIsland && audio.bgmEnabled) {
    audio.sfx.startBgm();
  } else if (!inIsland) {
    audio.sfx.stopBgm();
  }
});

export default router;
