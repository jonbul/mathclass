<script setup lang="ts">
import { ref, watch } from 'vue'

/** A QR code drawn on this device as one SVG path (dark on white in both themes, so cameras read it). */
const props = defineProps<{ text: string; label: string }>()
const QUIET = 4
const path = ref('')
const size = ref(0)

watch(
  () => props.text,
  async (text) => {
    try {
      const { default: qrcode } = await import('qrcode-generator')
      const qr = qrcode(0, 'M')
      qr.addData(text)
      qr.make()
      const n = qr.getModuleCount()
      let d = ''
      for (let r = 0; r < n; r++) for (let c = 0; c < n; c++) if (qr.isDark(r, c)) d += `M${c + QUIET} ${r + QUIET}h1v1h-1z`
      if (text !== props.text) return
      size.value = n + 2 * QUIET
      path.value = d
    } catch {
      /* the code and the link are on screen anyway */
    }
  },
  { immediate: true },
)
</script>

<template>
  <svg v-if="path" class="qr" :viewBox="`0 0 ${size} ${size}`" role="img" :aria-label="label" shape-rendering="crispEdges" data-testid="live-qr">
    <rect :width="size" :height="size" fill="#fff" />
    <path :d="path" fill="#000" />
  </svg>
</template>

<style scoped>
.qr {
  display: block;
  width: 100%;
  height: auto;
  border-radius: 12px;
}
</style>
