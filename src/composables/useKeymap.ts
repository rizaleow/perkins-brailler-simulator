import { ref, reactive } from 'vue'
import { invoke } from '@tauri-apps/api/core'

/**
 * Represents a key mapping from physical keys to braille dots.
 */
export interface KeymapEntry {
  dot: number
  key: string
  displayName: string
}

/**
 * Composable for managing keyboard to braille dot mappings.
 */
export function useKeymap() {
  // Current keymap as a reactive object
  const keymap = reactive<Record<number, string>>({
    1: 's',
    2: 'd',
    3: 'f',
    4: 'j',
    5: 'k',
    6: 'l'
  })

  // Currently assigning dot (null if none)
  const assigningDot = ref<number | null>(null)

  // Load current keymap from backend
  async function load() {
    try {
      const response: any = await invoke('get_keymap')
      // Convert dot_keys HashMap to our format
      for (const [key, dot] of Object.entries(response.dot_keys)) {
        const dotNum = dot as number
        const keyName = key.replace('Key', '').toLowerCase()
        keymap[dotNum] = keyName
      }
    } catch (e) {
      console.error('Failed to load keymap:', e)
    }
  }

  // Save the entire keymap
  async function save() {
    try {
      await invoke('set_keymap', { keymap: serializeKeymap() })
    } catch (e) {
      console.error('Failed to save keymap:', e)
      throw e
    }
  }

  // Set a single dot's key assignment
  async function setDotKey(dot: number, key: string) {
    try {
      // Convert to Tauri key format
      const tauriKey = formatKeyForTauri(key)
      await invoke('set_dot_key', { dot, key: tauriKey })
      keymap[dot] = key
    } catch (e) {
      console.error(`Failed to set dot ${dot} key:`, e)
      throw e
    }
  }

  // Start assigning a key to a dot
  function startAssignment(dot: number) {
    assigningDot.value = dot
  }

  // Cancel key assignment
  function cancelAssignment() {
    assigningDot.value = null
  }

  // Get the display name for a dot's key
  function getDotDisplayName(dot: number): string {
    return keymap[dot]?.toUpperCase() || ''
  }

  // Convert keymap to backend format
  function serializeKeymap(): any {
    const dotKeys: Record<string, number> = {}
    for (const [dot, key] of Object.entries(keymap)) {
      const tauriKey = formatKeyForTauri(key)
      dotKeys[tauriKey] = parseInt(dot)
    }
    return {
      dot_keys: dotKeys,
      space_key: 'Space',
      modifiers_passthrough: [
        'MetaLeft', 'MetaRight',
        'ControlLeft', 'ControlRight',
        'AltLeft', 'AltRight',
        'ShiftLeft', 'ShiftRight'
      ]
    }
  }

  // Format a key for Tauri (e.g., 's' -> 'KeyS')
  function formatKeyForTauri(key: string): string {
    const upper = key.toUpperCase()
    // Check if it's a single letter
    if (/^[A-Z]$/.test(upper)) {
      return 'Key' + upper
    }
    return upper
  }

  // Check if a key is valid for assignment
  function isValidKey(key: string): boolean {
    const lower = key.toLowerCase()
    const disallowed = [
      'control', 'ctrl', 'alt', 'option', 'shift', 'meta', 'cmd', 'win',
      'capslock', 'tab', 'enter', 'return', 'escape', 'esc', 'backspace',
      'delete', 'arrowup', 'arrowdown', 'arrowleft', 'arrowright', ' '
    ]
    return !disallowed.includes(lower) && key.length === 1
  }

  // Reset to default keymap
  async function resetToDefaults() {
    const defaults: Record<number, string> = {
      1: 's', 2: 'd', 3: 'f',
      4: 'j', 5: 'k', 6: 'l'
    }
    Object.assign(keymap, defaults)
    await save()
  }

  // Get all keymap entries as an array
  function getEntries(): KeymapEntry[] {
    return Array.from({ length: 6 }, (_, i) => ({
      dot: i + 1,
      key: keymap[i + 1],
      displayName: keymap[i + 1]?.toUpperCase() || ''
    }))
  }

  return {
    keymap,
    assigningDot,
    load,
    save,
    setDotKey,
    startAssignment,
    cancelAssignment,
    getDotDisplayName,
    isValidKey,
    resetToDefaults,
    getEntries
  }
}
