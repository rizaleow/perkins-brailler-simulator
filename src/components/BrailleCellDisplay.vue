<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { listen, UnlistenFn } from '@tauri-apps/api/event'

// Active dots being pressed
const activeDots = ref<number[]>([])

// Whether the display is visible (fades out after inactivity)
const isVisible = ref(true)
let fadeTimeout: ReturnType<typeof setTimeout> | null = null

// Listen for chord updates from backend
let unlisten: UnlistenFn | null = null

onMounted(async () => {
  unlisten = await listen('chord-update', (event: any) => {
    activeDots.value = event.payload.dots || []
    isVisible.value = true

    // Clear existing timeout
    if (fadeTimeout) {
      clearTimeout(fadeTimeout)
    }

    // Auto-hide after 2 seconds of inactivity
    fadeTimeout = setTimeout(() => {
      if (activeDots.value.length === 0) {
        isVisible.value = false
      }
    }, 2000)
  })
})

onUnmounted(() => {
  if (unlisten) {
    unlisten()
  }
  if (fadeTimeout) {
    clearTimeout(fadeTimeout)
  }
})

// Convert active dots to Unicode braille character
const unicodeChar = computed(() => {
  if (activeDots.value.length === 0) {
    return '⠀' // U+2800 braille blank (with wider space for visibility)
  }
  const bits = activeDots.value.reduce((acc, dot) => acc | (1 << (dot - 1)), 0)
  return String.fromCodePoint(0x2800 + bits)
})

// Check if display should be shown
const showDisplay = computed(() => {
  return isVisible.value || activeDots.value.length > 0
})
</script>

<template>
  <Teleport to="body">
    <Transition name="fade">
      <div v-if="showDisplay" class="braille-feedback">
        <div class="braille-cell">{{ unicodeChar }}</div>
        <div class="dots-label">
          <span v-if="activeDots.length === 0">Ready</span>
          <span v-else>Dots: {{ activeDots.join('-') }}</span>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.braille-feedback {
  position: fixed;
  bottom: 24px;
  right: 24px;
  padding: 1rem 1.25rem;
  background: rgba(0, 0, 0, 0.85);
  backdrop-filter: blur(8px);
  border-radius: 12px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
  border: 1px solid rgba(255, 255, 255, 0.1);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5rem;
  min-width: 100px;
  z-index: 9999;
}

.braille-cell {
  font-size: 48px;
  line-height: 1;
  color: white;
  font-family: 'Apple Braille', 'Braille', 'Noto Sans Braille', sans-serif;
  text-shadow: 0 0 12px rgba(255, 255, 255, 0.3);
}

.dots-label {
  font-size: 0.75rem;
  color: rgba(255, 255, 255, 0.7);
  font-family: monospace;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

/* Fade transition */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.3s ease, transform 0.3s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
  transform: translateY(10px);
}

/* Ensure braille characters render properly */
@font-face {
  font-family: 'Braille';
  src: local('Apple Braille'), local('Noto Sans Braille');
  unicode-range: U+2800-28FF;
}
</style>
