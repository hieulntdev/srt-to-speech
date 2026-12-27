import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

type Job = {
  subtitlePath: string;
  outputPath: string;
  voicePath: string;
  presetId?: string;
  ttsModel: 'vieneu' | 'melotts';
  meloLanguage: string;
  meloSpeaker: string;
  validateContent?: boolean;
};
type Project = { destination: string; stateDirectory: string };
type BackendEvent = { type: string; [field: string]: unknown };
type Callback = (event: BackendEvent) => void;

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw error instanceof Error ? error : new Error(String(error));
  }
}

const listeners = new Set<Callback>();
const desktopAPI = {
  openSrt: () => call<{ path: string; content: string } | null>('open_srt'),
  openVoice: () => call<string | null>('open_voice'),
  listPresets: () => call<{ id: string; label: string }[]>('list_presets'),
  selectOutput: () => call<string | null>('select_output'),
  startSynthesis: (job: Job & { workers: number; retry: boolean }) =>
    call<Project>('run_job', { action: 'start', job }),
  retrySegment: (job: Job & { position: number }) =>
    call<Project>('run_job', { action: 'retry', job }),
  saveProject: (job: Job) => call<Project>('run_job', { action: 'package', job }),
  validateContent: (job: Job) => call<Project>('run_job', { action: 'validate', job }),
  cancelSynthesis: () => call<boolean>('cancel'),
  async previewAudio(filename: string) {
    const bytes = await call<ArrayBuffer>('preview', { filename });
    return URL.createObjectURL(new Blob([bytes], { type: 'audio/wav' }));
  },
  onBackendEvent(callback: Callback) {
    listeners.add(callback);
    return () => listeners.delete(callback);
  }
};

declare global {
  interface Window { desktopAPI: typeof desktopAPI }
}

async function importPreferences() {
  const marker = 'srtts:preferences-imported';
  if (localStorage.getItem(marker)) return;
  const settings = await call<Record<string, string>>('preferences');
  for (const [key, value] of Object.entries(settings)) {
    if (localStorage.getItem(key) === null) localStorage.setItem(key, value);
  }
  localStorage.setItem(marker, '1');
}

window.desktopAPI = Object.freeze(desktopAPI);
await importPreferences().catch(console.error);
const unlisten = await listen<BackendEvent>('backend:event', ({ payload }) => {
  listeners.forEach(callback => callback(payload));
});
window.addEventListener('pagehide', unlisten, { once: true });
await import('./renderer.js');
