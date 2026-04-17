import { create } from 'zustand';
import type { Config, AudioDevice } from './types';
import { api } from './invoke';

interface AppStore {
  config: Config | null;
  inputDevices: AudioDevice[];
  outputDevices: AudioDevice[];
  activePageId: string | null;
  playingButtonId: string | null;
  micMuted: boolean;

  loadConfig: () => Promise<void>;
  loadDevices: () => Promise<void>;
  setActivePageId: (id: string) => void;
  setPlayingButtonId: (id: string | null) => void;
  setMicMuted: (muted: boolean) => void;
  refreshConfig: () => Promise<void>;
}

export const useStore = create<AppStore>((set) => ({
  config: null,
  inputDevices: [],
  outputDevices: [],
  activePageId: null,
  playingButtonId: null,
  micMuted: false,

  loadConfig: async () => {
    const config = await api.getConfig();
    set({
      config,
      activePageId: config.pages[0]?.id ?? null,
    });
  },

  loadDevices: async () => {
    const [inputDevices, outputDevices] = await Promise.all([
      api.getInputDevices(),
      api.getOutputDevices(),
    ]);
    set({ inputDevices, outputDevices });
  },

  setActivePageId: (id) => set({ activePageId: id }),
  setPlayingButtonId: (id) => set({ playingButtonId: id }),
  setMicMuted: (micMuted) => set({ micMuted }),

  refreshConfig: async () => {
    const config = await api.getConfig();
    set({ config });
  },
}));
