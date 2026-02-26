<script setup lang="ts">
import { onMounted } from 'vue'
import SettingsPanel from './components/SettingsPanel.vue'
import BrailleCellDisplay from './components/BrailleCellDisplay.vue'
import { useBrailleMode } from './composables/useBrailleMode'

const { init: initBrailleMode } = useBrailleMode()

onMounted(async () => {
  // Initialize braille mode state
  await initBrailleMode()
})
</script>

<template>
  <div class="app">
    <!-- Main Settings Panel -->
    <SettingsPanel />

    <!-- Braille Cell Feedback Popup (shown when typing) -->
    <BrailleCellDisplay />
  </div>
</template>

<style>
:root {
  /* Light theme (default) */
  --text-primary: #1a1a1a;
  --text-secondary: #6b7280;
  --bg-primary: #ffffff;
  --bg-secondary: #f3f4f6;
  --bg-tertiary: #e5e7eb;
  --bg-hover: #e5e7eb;
  --border-color: #d1d5db;
  --accent-color: #3b82f6;
  --accent-rgb: 59, 130, 246;
  --success-color: #4ade80;
  --warning-color: #f59e0b;
  --error-color: #ef4444;
}

@media (prefers-color-scheme: dark) {
  :root {
    --text-primary: #f9fafb;
    --text-secondary: #9ca3af;
    --bg-primary: #111827;
    --bg-secondary: #1f2937;
    --bg-tertiary: #374151;
    --bg-hover: #374151;
    --border-color: #4b5563;
    --accent-color: #60a5fa;
    --accent-rgb: 96, 165, 250;
  }
}

* {
  box-sizing: border-box;
  margin: 0;
  padding: 0;
}

html, body, #app {
  width: 100%;
  height: 100%;
  overflow: hidden;
}

body {
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, sans-serif;
  font-size: 16px;
  line-height: 1.5;
  color: var(--text-primary);
  background-color: var(--bg-primary);
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
}

.app {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
}

/* Scrollbar styling */
::-webkit-scrollbar {
  width: 8px;
  height: 8px;
}

::-webkit-scrollbar-track {
  background: var(--bg-secondary);
}

::-webkit-scrollbar-thumb {
  background: var(--border-color);
  border-radius: 4px;
}

::-webkit-scrollbar-thumb:hover {
  background: var(--text-secondary);
}

/* Selection styling */
::selection {
  background: var(--accent-color);
  color: white;
}
</style>
