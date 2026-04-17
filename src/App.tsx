import { useEffect, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { useStore } from './store';
import { api } from './invoke';
import MainLayout from './components/MainLayout';
import SetupWizard from './components/SetupWizard';

export default function App() {
  const { loadConfig, loadDevices, setPlayingButtonId, config } = useStore();
  const [setupDone, setSetupDone] = useState<boolean | null>(null);

  useEffect(() => {
    api.checkVirtualDevice().then((ok) => setSetupDone(ok));
  }, []);

  useEffect(() => {
    if (setupDone) {
      loadConfig();
      loadDevices();
    }
  }, [setupDone]);

  // Register existing hotkeys whenever config changes
  useEffect(() => {
    if (!config) return;
    config.pages.flatMap((p) => p.buttons).forEach((b) => {
      if (b.hotkey) {
        api.registerHotkey(b.hotkey, b.file_path, b.volume).catch(console.error);
      }
    });
  }, [config?.pages]);

  useEffect(() => {
    const unlistenStart = listen<string>('sound-started', (event) => {
      const filePath = event.payload;
      const found = config?.pages
        .flatMap((p) => p.buttons)
        .find((b) => b.file_path === filePath);
      setPlayingButtonId(found?.id ?? null);
    });

    const unlistenStop = listen('sound-stopped', () => {
      setPlayingButtonId(null);
    });

    return () => {
      unlistenStart.then((f) => f());
      unlistenStop.then((f) => f());
    };
  }, [config]);

  if (setupDone === null) return null;
  if (!setupDone) return <SetupWizard onComplete={() => setSetupDone(true)} />;
  if (!config) return <div style={{ padding: 24 }}>Loading...</div>;

  return <MainLayout />;
}
