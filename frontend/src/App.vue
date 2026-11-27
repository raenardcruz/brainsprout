<script setup lang="ts">
import { computed } from 'vue';
import { useRoute } from 'vue-router';
import TopNav from './components/TopNav.vue';
import { useAuthStore } from './stores/auth';

const route = useRoute();
const auth = useAuthStore();

const showNav = computed(() => {
  return Boolean(auth.user) && route.name !== 'play' && route.name !== 'topic-review' && route.name !== 'global-review' && route.name !== 'auth';
});
</script>

<template>
  <div class="min-h-dvh flex flex-col overflow-x-hidden">
    <TopNav v-if="showNav" />
    <main class="flex-1">
      <RouterView />
    </main>
  </div>
</template>
