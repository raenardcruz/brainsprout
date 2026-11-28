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

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/auth', name: 'auth', component: AuthView, meta: { public: true } },
    { path: '/', name: 'home', component: HomeView },
    { path: '/library', name: 'library', component: LibraryView },
    { path: '/topics/:id', name: 'topic', component: TopicPathView },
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

export default router;
