<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import KeymapEditor from './KeymapEditor.vue'

type TabId = 'general' | 'keymap' | 'audio' | 'languages'

const activeTab = ref<TabId>('general')
const brailleModeEnabled = ref(false)
const globalHotkey = ref('Cmd+Shift+B')
const selectedLanguage = ref('en-US-g2.ctb')
const availableLanguages = ref<string[]>([])

// Audio settings
const clickVolume = ref(50)
const embossVolume = ref(50)

onMounted(async () => {
  // Load settings
  await loadSettings()
})

async function loadSettings() {
  try {
    // Get braille mode
    brailleModeEnabled.value = await invoke('get_braille_mode')

    // Get hotkey
    globalHotkey.value = await invoke('get_hotkey')

    // Get language
    selectedLanguage.value = await invoke('get_language')

    // Get languages
    availableLanguages.value = await invoke('get_supported_languages')

    // Get audio volumes
    const [click, emboss] = await invoke<[number, number]>('get_audio_volumes')
    clickVolume.value = Math.round(click * 100)
    embossVolume.value = Math.round(emboss * 100)
  } catch (e) {
    console.error('Failed to load settings:', e)
  }
}

async function toggleBrailleMode() {
  try {
    const newState = await invoke('toggle_braille_mode')
    brailleModeEnabled.value = newState as boolean
  } catch (e) {
    console.error('Failed to toggle braille mode:', e)
  }
}

async function saveHotkey() {
  try {
    await invoke('set_hotkey', { hotkey: globalHotkey.value })
  } catch (e) {
    console.error('Failed to save hotkey:', e)
  }
}

async function saveLanguage() {
  try {
    await invoke('set_language', { language: selectedLanguage.value })
  } catch (e) {
    console.error('Failed to save language:', e)
  }
}

async function setAudioVolume() {
  try {
    await invoke('set_audio_volumes', {
      click: clickVolume.value / 100,
      emboss: embossVolume.value / 100
    })
  } catch (e) {
    console.error('Failed to save audio volumes:', e)
  }
}

function getTabName(tab: TabId): string {
  const names: Record<TabId, string> = {
    general: 'General',
    keymap: 'Keymap',
    audio: 'Audio',
    languages: 'Languages'
  }
  return names[tab]
}
</script>

<template>
  <div class="settings-panel">
    <!-- Tabs -->
    <div class="tabs">
      <button
        v-for="tab in ['general', 'keymap', 'audio', 'languages'] as TabId"
        :key="tab"
        :class="{ active: activeTab === tab }"
        @click="activeTab = tab"
      >
        {{ getTabName(tab) }}
      </button>
    </div>

    <!-- Tab Content -->
    <div class="tab-content">
      <!-- General Tab -->
      <div v-if="activeTab === 'general'" class="tab-pane">
        <h3>General Settings</h3>

        <!-- Braille Mode Toggle -->
        <div class="setting-row">
          <div class="setting-info">
            <label class="setting-label">Braille Mode</label>
            <span class="setting-description">
              When enabled, keyboard input is converted to braille
            </span>
          </div>
          <button
            class="toggle-button"
            :class="{ on: brailleModeEnabled }"
            @click="toggleBrailleMode"
          >
            <span class="toggle-indicator" />
            <span class="toggle-text">
              {{ brailleModeEnabled ? 'ON' : 'OFF' }}
            </span>
          </button>
        </div>

        <!-- Global Hotkey -->
        <div class="setting-row">
          <div class="setting-info">
            <label class="setting-label">Global Hotkey</label>
            <span class="setting-description">
              Press this key combination anywhere to toggle braille mode
            </span>
          </div>
          <input
            v-model="globalHotkey"
            @blur="saveHotkey"
            class="text-input"
            placeholder="Cmd+Shift+B"
          />
        </div>

        <!-- Status -->
        <div class="status-box">
          <div class="status-item">
            <span class="status-label">Status:</span>
            <span :class="['status-value', brailleModeEnabled ? 'active' : 'inactive']">
              {{ brailleModeEnabled ? 'Active' : 'Inactive' }}
            </span>
          </div>
        </div>
      </div>

      <!-- Keymap Tab -->
      <div v-if="activeTab === 'keymap'" class="tab-pane">
        <KeymapEditor />
      </div>

      <!-- Audio Tab -->
      <div v-if="activeTab === 'audio'" class="tab-pane">
        <h3>Audio Feedback</h3>
        <p class="subtitle">
          Adjust the volume of mechanical sounds when typing braille.
        </p>

        <!-- Click Volume -->
        <div class="setting-row">
          <div class="setting-info">
            <label class="setting-label">Click Volume</label>
            <span class="setting-description">
              Sound when pressing a dot key
            </span>
          </div>
          <div class="volume-control">
            <input
              type="range"
              v-model.number="clickVolume"
              @input="setAudioVolume"
              min="0"
              max="100"
              class="slider"
            />
            <span class="volume-value">{{ clickVolume }}%</span>
          </div>
        </div>

        <!-- Emboss Volume -->
        <div class="setting-row">
          <div class="setting-info">
            <label class="setting-label">Emboss Volume</label>
            <span class="setting-description">
              Sound when committing a braille cell
            </span>
          </div>
          <div class="volume-control">
            <input
              type="range"
              v-model.number="embossVolume"
              @input="setAudioVolume"
              min="0"
              max="100"
              class="slider"
            />
            <span class="volume-value">{{ embossVolume }}%</span>
          </div>
        </div>

        <!-- Test Audio -->
        <div class="setting-row">
          <div class="setting-info">
            <label class="setting-label">Test Audio</label>
          </div>
          <button class="button-secondary" @click="invoke('test_keymap_key')">
            Play Test Sound
          </button>
        </div>
      </div>

      <!-- Languages Tab -->
      <div v-if="activeTab === 'languages'" class="tab-pane">
        <h3>Braille Translation Tables</h3>
        <p class="subtitle">
          Select the braille translation table for your language.
        </p>

        <div class="setting-row">
          <div class="setting-info">
            <label class="setting-label">Language</label>
          </div>
          <select
            v-model="selectedLanguage"
            @change="saveLanguage"
            class="select-input"
          >
            <option v-for="lang in availableLanguages" :key="lang" :value="lang">
              {{ lang }}
            </option>
          </select>
        </div>

        <div class="info-box">
          <h4>About Translation Tables</h4>
          <p>
            Translation tables define how braille patterns are converted to text.
            Grade 2 tables include contractions for common words and patterns.
          </p>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-panel {
  width: 100%;
  max-width: 700px;
  margin: 0 auto;
  padding: 1rem;
}

/* Tabs */
.tabs {
  display: flex;
  gap: 0.5rem;
  border-bottom: 2px solid var(--border-color);
  margin-bottom: 1.5rem;
}

.tabs button {
  padding: 0.75rem 1.25rem;
  background: transparent;
  border: none;
  border-bottom: 2px solid transparent;
  margin-bottom: -2px;
  cursor: pointer;
  font-size: 0.95rem;
  color: var(--text-secondary);
  transition: all 0.2s ease;
}

.tabs button:hover {
  color: var(--text-primary);
}

.tabs button.active {
  color: var(--accent-color);
  border-bottom-color: var(--accent-color);
}

/* Tab Content */
.tab-content {
  padding: 0.5rem 0;
}

.tab-pane h3 {
  margin-bottom: 0.5rem;
  color: var(--text-primary);
}

.subtitle {
  color: var(--text-secondary);
  margin-bottom: 1.5rem;
  font-size: 0.9rem;
}

/* Settings Rows */
.setting-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 1rem 0;
  border-bottom: 1px solid var(--border-color);
}

.setting-row:last-child {
  border-bottom: none;
}

.setting-info {
  flex: 1;
}

.setting-label {
  display: block;
  font-weight: 500;
  color: var(--text-primary);
}

.setting-description {
  font-size: 0.85rem;
  color: var(--text-secondary);
  margin-top: 0.25rem;
  display: block;
}

/* Toggle Button */
.toggle-button {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.5rem 1rem;
  background: var(--bg-secondary);
  border: 2px solid var(--border-color);
  border-radius: 24px;
  cursor: pointer;
  transition: all 0.2s ease;
  min-width: 80px;
  justify-content: center;
}

.toggle-button:hover {
  border-color: var(--accent-color);
}

.toggle-button.on {
  background: var(--accent-color);
  border-color: var(--accent-color);
}

.toggle-indicator {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: var(--text-secondary);
  transition: all 0.2s ease;
}

.toggle-button.on .toggle-indicator {
  background: white;
}

.toggle-text {
  font-weight: 600;
  font-size: 0.9rem;
}

.toggle-button.on .toggle-text {
  color: white;
}

/* Inputs */
.text-input, .select-input {
  padding: 0.5rem 0.75rem;
  background: var(--bg-secondary);
  border: 2px solid var(--border-color);
  border-radius: 6px;
  color: var(--text-primary);
  font-size: 0.95rem;
  min-width: 150px;
}

.text-input:focus, .select-input:focus {
  outline: none;
  border-color: var(--accent-color);
}

/* Volume Control */
.volume-control {
  display: flex;
  align-items: center;
  gap: 1rem;
  min-width: 200px;
}

.slider {
  flex: 1;
  height: 6px;
  border-radius: 3px;
  background: var(--bg-secondary);
  outline: none;
  -webkit-appearance: none;
}

.slider::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background: var(--accent-color);
  cursor: pointer;
}

.volume-value {
  min-width: 45px;
  text-align: right;
  font-weight: 500;
  color: var(--text-primary);
}

/* Buttons */
.button-secondary {
  padding: 0.5rem 1rem;
  background: var(--bg-secondary);
  border: 2px solid var(--border-color);
  border-radius: 6px;
  color: var(--text-primary);
  cursor: pointer;
  transition: all 0.2s ease;
}

.button-secondary:hover {
  border-color: var(--accent-color);
  background: var(--bg-hover);
}

/* Status Box */
.status-box {
  display: flex;
  gap: 1rem;
  padding: 1rem;
  background: var(--bg-secondary);
  border-radius: 8px;
  margin-top: 1rem;
}

.status-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.status-label {
  color: var(--text-secondary);
  font-size: 0.9rem;
}

.status-value {
  font-weight: 600;
  font-size: 0.9rem;
}

.status-value.active {
  color: var(--success-color, #4ade80);
}

.status-value.inactive {
  color: var(--text-secondary);
}

/* Info Box */
.info-box {
  padding: 1rem;
  background: var(--bg-secondary);
  border-radius: 8px;
  border-left: 4px solid var(--accent-color);
  margin-top: 1rem;
}

.info-box h4 {
  margin: 0 0 0.5rem 0;
  color: var(--text-primary);
}

.info-box p {
  margin: 0;
  color: var(--text-secondary);
  font-size: 0.9rem;
  line-height: 1.5;
}
</style>
