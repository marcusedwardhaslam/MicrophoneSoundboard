import { open } from '@tauri-apps/plugin-dialog';
import { useStore } from '../store';
import { api } from '../invoke';
import SoundButton from './SoundButton';
import type { Page } from '../types';

export default function ButtonGrid({ page }: { page: Page }) {
  const { refreshConfig } = useStore();

  const addButton = async () => {
    try {
      const file = await open({
        multiple: false,
        filters: [{ name: 'Audio', extensions: ['mp3', 'ogg', 'wav', 'flac'] }],
      });
      if (file == null) return;
      const path = typeof file === 'string' ? file : file[0];
      if (!path) return;
      const label =
        path
          .split(/[\\/]/)
          .pop()
          ?.replace(/\.[^.]+$/, '') ?? 'Sound';
      await api.addButton(page.id, label, path);
      await refreshConfig();
    } catch (err) {
      alert(`Failed to add sound: ${err}`);
    }
  };

  return (
    <div style={{ display: 'flex', flexWrap: 'wrap', gap: 10, alignContent: 'flex-start' }}>
      {page.buttons.map((btn) => (
        <SoundButton key={btn.id} button={btn} pageId={page.id} />
      ))}
      <button
        onClick={addButton}
        style={{
          width: 100,
          height: 80,
          background: 'var(--surface)',
          border: '2px dashed var(--border)',
          borderRadius: 'var(--radius)',
          color: 'var(--text-dim)',
          cursor: 'pointer',
          fontSize: 28,
        }}
        title='Add sound'
      >
        +
      </button>
    </div>
  );
}
