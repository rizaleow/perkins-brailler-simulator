import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen, UnlistenFn } from '@tauri-apps/api/event'

/**
 * Composable for managing braille mode state.
 * Provides reactive access to the braille mode toggle and
 * methods to change it.
 */
export function useBrailleMode() {
  const isEnabled = ref(false)
  let unlisten: UnlistenFn | null = null

  // Initialize by fetching current state
  async function init() {
    try {
      isEnabled.value = await invoke<boolean>('get_braille_mode')

      // Listen for mode changes from backend (e.g., via global hotkey)
      unlisten = await listen('braille-mode-changed', (event) => {
        isEnabled.value = event.payload as boolean
      })
    } catch (e) {
      console.error('Failed to initialize braille mode:', e)
    }
  }

  // Toggle braille mode
  async function toggle() {
    try {
      const newState = await invoke<boolean>('toggle_braille_mode')
      isEnabled.value = newState
      return newState
    } catch (e) {
      console.error('Failed to toggle braille mode:', e)
      throw e
    }
  }

  // Set braille mode to specific state
  async function set(enabled: boolean) {
    try {
      await invoke('set_braille_mode', { enabled })
      isEnabled.value = enabled
    } catch (e) {
      console.error('Failed to set braille mode:', e)
      throw e
    }
  }

  // Computed properties
  const isDisabled = computed(() => !isEnabled.value)
  const statusText = computed(() => isEnabled.value ? 'Active' : 'Inactive')
  const statusClass = computed(() => isEnabled.value ? 'active' : 'inactive')

  // Cleanup
  function cleanup() {
    if (unlisten) {
      unlisten()
    }
  }

  return {
    isEnabled,
    isDisabled,
    statusText,
    statusClass,
    toggle,
    set,
    init,
    cleanup
  }
}
