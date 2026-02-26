<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

// Dot key assignments (1-6)
const dotKeys = ref<Record<number, string>>({
  1: 's', 2: 'd', 3: 'f',
  4: 'j', 5: 'k', 6: 'l'
})

// Currently assigning dot
const assigningDot = ref<number | null>(null)

// Active dots being pressed (visual feedback)
const activeDots = ref<Set<number>>(new Set())

// Listen for active chord updates from backend
onMounted(async () => {
  // Load current keymap
  try {
    const keymap = await invoke<any>('get_keymap')
    // Convert dot_keys HashMap to our format
    for (const [key, dot] of Object.entries(keymap.dot_keys)) {
      dotKeys.value[dot as number] = key.replace('Key', '').toLowerCase()
    }
  } catch (e) {
    console.error('Failed to load keymap:', e)
  }

  // Listen for chord updates
  const unlisten = await listen('chord-update', (event: any) => {
    activeDots.value = new Set(event.payload.dots || [])
  })

  // Cleanup on unmount
  onUnmounted(() => {
    unlisten()
  })
})

// Start assigning a key to a dot
async function startAssignment(dot: number) {
  assigningDot.value = dot
  // Listen for next keypress
  document.addEventListener('keydown', handleKeyPress)
}

// Handle key press during assignment
async function handleKeyPress(event: KeyboardEvent) {
  if (assigningDot.value === null) return

  event.preventDefault()
  event.stopPropagation()

  const dot = assigningDot.value
  const key = event.key.toLowerCase()

  // Don't allow modifier keys as dot keys
  const disallowedKeys = ['control', 'alt', 'shift', 'meta', 'capslock', 'tab', 'enter', 'escape', ' ']
  if (disallowedKeys.includes(key)) {
    assigningDot.value = null
    document.removeEventListener('keydown', handleKeyPress)
    return
  }

  // Update the keymap
  dotKeys.value[dot] = key

  try {
    // Convert to Tauri key format (e.g., 's' -> 'KeyS')
    const tauriKey = key.toUpperCase().padStart(3, 'A').length === 1
      ? 'Key' + key.toUpperCase()
      : key

    await invoke('set_dot_key', { dot, key: tauriKey })
    await invoke('test_keymap_key')
  } catch (e) {
    console.error('Failed to set dot key:', e)
  }

  assigningDot.value = null
  document.removeEventListener('keydown', handleKeyPress)
}

// Get display name for a key
function getKeyName(key: string): string {
  return key.toUpperCase()
}

// Check if a dot is currently active
function isDotActive(dot: number): boolean {
  return activeDots.value.has(dot)
}
</script>

<template>
  <div class="keymap-editor">
    <h2>Keyboard Mapping</h2>
    <p class="subtitle">
      Click on a dot button, then press the key you want to assign to it.
      The default mapping uses the home row (s,d,f,j,k,l).
    </p>

    <!-- Visual Braille Cell Display -->
    <div class="braille-cell-visual">
      <div class="cell-column" v-for="col in 2" :key="col">
        <div
          v-for="row in 3"
          :key="`${col}-${row}`"
          class="braille-dot"
          :class="{ active: isDotActive(row + (col - 1) * 3) }"
          :title="`Dot ${row + (col - 1) * 3}`"
        >
          {{ row + (col - 1) * 3 }}
        </div>
      </div>
    </div>

    <!-- Key Assignments Grid -->
    <div class="key-assignments">
      <div
        v-for="dot in 6"
        :key="dot"
        class="key-row"
        :class="{ assigning: assigningDot === dot }"
      >
        <span class="dot-label">Dot {{ dot }}</span>
        <button
          class="key-button"
          :class="{ assigning: assigningDot === dot }"
          @click="startAssignment(dot)"
          :disabled="assigningDot !== null && assigningDot !== dot"
        >
          <span v-if="assigningDot === dot">Press a key...</span>
          <span v-else>{{ getKeyName(dotKeys[dot]) }}</span>
        </button>
      </div>
    </div>

    <div class="info-box">
      <h4>Default Mapping (Perkins Style)</h4>
      <ul>
        <li><strong>Left hand:</strong> s (dot 1), d (dot 2), f (dot 3)</li>
        <li><strong>Right hand:</strong> j (dot 4), k (dot 5), l (dot 6)</li>
        <li><strong>Space:</strong> Commits the braille cell</li>
      </ul>
    </div>
  </div>
</template>

<style scoped>
.keymap-editor {
  padding: 1rem;
  max-width: 600px;
  margin: 0 auto;
}

h2 {
  margin-bottom: 0.5rem;
  color: var(--text-primary);
}

.subtitle {
  color: var(--text-secondary);
  margin-bottom: 1.5rem;
  font-size: 0.9rem;
}

/* Visual Braille Cell */
.braille-cell-visual {
  display: flex;
  gap: 0.5rem;
  justify-content: center;
  margin-bottom: 2rem;
  padding: 1.5rem;
  background: var(--bg-secondary);
  border-radius: 12px;
}

.cell-column {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.braille-dot {
  width: 48px;
  height: 48px;
  border-radius: 50%;
  background: var(--bg-tertiary);
  border: 2px solid var(--border-color);
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: bold;
  color: var(--text-secondary);
  transition: all 0.2s ease;
}

.braille-dot.active {
  background: var(--accent-color);
  border-color: var(--accent-color);
  color: white;
  transform: scale(1.1);
  box-shadow: 0 0 12px var(--accent-color);
}

/* Key Assignments */
.key-assignments {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1rem;
  margin-bottom: 1.5rem;
}

.key-row {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5rem;
  padding: 0.75rem;
  background: var(--bg-secondary);
  border-radius: 8px;
  border: 2px solid transparent;
  transition: all 0.2s ease;
}

.key-row.assignigning {
  border-color: var(--accent-color);
  background: rgba(var(--accent-rgb), 0.1);
}

.dot-label {
  font-size: 0.85rem;
  color: var(--text-secondary);
  font-weight: 500;
}

.key-button {
  min-width: 64px;
  padding: 0.5rem 1rem;
  font-size: 1.1rem;
  font-weight: bold;
  font-family: monospace;
  background: var(--bg-tertiary);
  border: 2px solid var(--border-color);
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.2s ease;
  color: var(--text-primary);
}

.key-button:hover:not(:disabled) {
  background: var(--bg-hover);
  border-color: var(--accent-color);
}

.key-button.assigning {
  background: var(--accent-color);
  color: white;
  border-color: var(--accent-color);
  animation: pulse 1s infinite;
}

.key-button:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

@keyframes pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.7; }
}

/* Info Box */
.info-box {
  padding: 1rem;
  background: var(--bg-secondary);
  border-radius: 8px;
  border-left: 4px solid var(--accent-color);
}

.info-box h4 {
  margin: 0 0 0.5rem 0;
  color: var(--text-primary);
}

.info-box ul {
  margin: 0;
  padding-left: 1.5rem;
  color: var(--text-secondary);
}

.info-box li {
  margin-bottom: 0.25rem;
}
</style>
