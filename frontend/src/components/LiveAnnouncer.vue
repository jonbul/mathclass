<script setup lang="ts">
import { announcement } from '@/composables/useAnnouncer'

/** The app's single polite live region (cycle 20). Mounted once, in App.vue. */
</script>

<template>
  <div class="sr-only" role="status" aria-live="polite" aria-atomic="true" data-testid="live-announcer">{{ announcement }}</div>
</template>
