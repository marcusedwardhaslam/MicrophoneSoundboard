import type { Button } from '../types';

interface Props {
  button: Button;
  pageId: string;
}

export default function SoundButton({ button }: Props) {
  return (
    <button
      style={{
        width: 100,
        height: 80,
        background: 'var(--surface2)',
        border: '2px solid var(--border)',
        borderRadius: 'var(--radius)',
        color: 'var(--text)',
        cursor: 'pointer',
        fontSize: 12,
        fontWeight: 600,
        padding: 8,
        wordBreak: 'break-word',
      }}
    >
      {button.label}
    </button>
  );
}
