import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

/**
 * Composable for managing audio feedback settings.
 */
export function useAudio() {
  const clickVolume = ref(50)  // 0-100
  const embossVolume = ref(50) // 0-100
  const isEnabled = ref(true)

  // Load audio settings from backend
  async function load() {
    try {
      const [click, emboss] = await invoke<[number, number]>('get_audio_volumes')
      clickVolume.value = Math.round(click * 100)
      embossVolume.value = Math.round(emboss * 100)
    } catch (e) {
      console.error('Failed to load audio settings:', e)
    }
  }

  // Save audio settings to backend
  async function save() {
    try {
      await invoke('set_audio_volumes', {
        click: clickVolume.value / 100,
        emboss: embossVolume.value / 100
      })
    } catch (e) {
      console.error('Failed to save audio settings:', e)
      throw e
    }
  }

  // Set click volume (0-100)
  async function setClickVolume(volume: number) {
    clickVolume.value = Math.max(0, Math.min(100, volume))
    await save()
  }

  // Set emboss volume (0-100)
  async function setEmbossVolume(volume: number) {
    embossVolume.value = Math.max(0, Math.min(100, volume))
    await save()
  }

  // Play a test click sound
  async function playClick() {
    try {
      await invoke('test_keymap_key')
    } catch (e) {
      console.error('Failed to play click sound:', e)
    }
  }

  // Mute all audio
  function mute() {
    clickVolume.value = 0
    embossVolume.value = 0
  }

  // Unmute (restore to previous or default)
  async function unmute() {
    clickVolume.value = 50
    embossVolume.value = 50
    await save()
  }

  // Toggle mute state
  async function toggleMute() {
    if (clickVolume.value === 0 && embossVolume.value === 0) {
      await unmute()
    } else {
      mute()
      await save()
    }
  }

  // Computed properties
  const isMuted = computed(() => clickVolume.value === 0 && embossVolume.value === 0)
  const clickVolumeDecimal = computed(() => clickVolume.value / 100)
  const embossVolumeDecimal = computed(() => embossVolume.value / 100)

  return {
    clickVolume,
    embossVolume,
    isEnabled,
    isMuted,
    clickVolumeDecimal,
    embossVolumeDecimal,
    load,
    save,
    setClickVolume,
    setEmbossVolume,
    playClick,
    mute,
    unmute,
    toggleMute
  }
}
