import { useState } from 'react';
import { useStore } from '../store';
import { api } from '../invoke';
import ButtonContextMenu from './ButtonContextMenu';
import type { Button } from '../types';

interface Props {
  button: Button;
  pageId: string;
}

export default function SoundButton({ button, pageId }: Props) {
  const { playingButtonId, refreshConfig } = useStore();
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null);

  const isPlaying = playingButtonId === button.id;

  const handleClick = () => {
    api.triggerSound(button.file_path, button.volume);
  };

  const handleContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    setMenu({ x: e.clientX, y: e.clientY });
  };

  const update = async (patch: Partial<Button>) => {
    await api.updateButton(pageId, { ...button, ...patch });
    await refreshConfig();
  };

  return (
    <>
      <button
        onClick={handleClick}
        onContextMenu={handleContextMenu}
        style={{
          width: 100,
          height: 80,
          background: isPlaying ? 'var(--accent)' : 'var(--surface2)',
          border: `2px solid ${isPlaying ? 'var(--accent)' : 'var(--border)'}`,
          borderRadius: 'var(--radius)',
          color: 'var(--text)',
          cursor: 'pointer',
          fontSize: 12,
          fontWeight: 600,
          padding: 8,
          wordBreak: 'break-word',
          transition: 'background 0.1s, border-color 0.1s',
        }}
        title={button.hotkey ? `Hotkey: ${button.hotkey}` : undefined}
      >
        {button.label}
        {button.hotkey && (
          <div style={{ fontSize: 9, color: isPlaying ? 'rgba(255,255,255,0.7)' : 'var(--text-dim)', marginTop: 4 }}>
            {button.hotkey}
          </div>
        )}
      </button>

      {menu && (
        <ButtonContextMenu
          button={button}
          x={menu.x}
          y={menu.y}
          onClose={() => setMenu(null)}
          onDelete={async () => {
            await api.deleteButton(pageId, button.id);
            await refreshConfig();
          }}
          onRename={(label) => update({ label })}
          onReassign={(file_path) => update({ file_path })}
          onSetVolume={(volume) => update({ volume })}
          onSetHotkey={async (hotkey) => {
            if (button.hotkey) await api.unregisterHotkey(button.hotkey).catch(() => {});
            await update({ hotkey });
            if (hotkey) await api.registerHotkey(hotkey, button.file_path, button.volume).catch(console.error);
          }}
        />
      )}
    </>
  );
}
