import { useEffect, useRef } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import type { Button } from '../types';

interface Props {
  button: Button;
  x: number;
  y: number;
  onClose: () => void;
  onDelete: () => void;
  onRename: (label: string) => void;
  onReassign: (filePath: string) => void;
  onSetVolume: (volume: number) => void;
  onSetHotkey: (hotkey: string | null) => void;
}

export default function ButtonContextMenu({
  button, x, y, onClose, onDelete, onRename, onReassign, onSetVolume, onSetHotkey,
}: Props) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const handler = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) onClose();
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [onClose]);

  const menuStyle: React.CSSProperties = {
    position: 'fixed', left: x, top: y,
    background: 'var(--surface2)',
    border: '1px solid var(--border)',
    borderRadius: 'var(--radius)',
    padding: '4px 0',
    minWidth: 160,
    zIndex: 9999,
    boxShadow: '0 4px 20px rgba(0,0,0,0.4)',
  };

  const itemStyle: React.CSSProperties = {
    padding: '7px 14px',
    cursor: 'pointer',
    fontSize: 13,
  };

  const reassign = async () => {
    const file = await open({
      multiple: false,
      filters: [{ name: 'Audio', extensions: ['mp3', 'ogg', 'wav', 'flac'] }],
    });
    if (file != null) {
      const path = typeof file === 'string' ? file : file[0];
      if (path) onReassign(path);
    }
    onClose();
  };

  const rename = () => {
    const label = window.prompt('Button label:', button.label);
    if (label !== null) onRename(label);
    onClose();
  };

  const setVolume = () => {
    const v = window.prompt('Volume (0–100):', String(Math.round(button.volume * 100)));
    if (v !== null) {
      const parsed = parseInt(v, 10);
      if (!isNaN(parsed)) onSetVolume(Math.min(1, Math.max(0, parsed / 100)));
    }
    onClose();
  };

  const assignHotkey = () => {
    const hk = window.prompt('Hotkey (e.g. ctrl+shift+1), or blank to clear:', button.hotkey ?? '');
    if (hk !== null) onSetHotkey(hk.trim() || null);
    onClose();
  };

  const items = [
    { label: 'Rename…', action: rename },
    { label: 'Reassign file…', action: reassign },
    { label: 'Set volume…', action: setVolume },
    { label: 'Assign hotkey…', action: assignHotkey },
    { label: 'Delete', action: () => { onDelete(); onClose(); } },
  ];

  return (
    <div ref={ref} style={menuStyle}>
      {items.map(({ label, action }) => (
        <div
          key={label}
          style={{ ...itemStyle, color: label === 'Delete' ? 'var(--accent)' : 'var(--text)' }}
          onClick={action}
          onMouseEnter={(e) => (e.currentTarget.style.background = 'rgba(255,255,255,0.05)')}
          onMouseLeave={(e) => (e.currentTarget.style.background = 'transparent')}
        >
          {label}
        </div>
      ))}
    </div>
  );
}
