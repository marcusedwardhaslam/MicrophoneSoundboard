import { useState } from 'react';

interface PageTabProps {
  name: string;
  active: boolean;
  onClick: () => void;
  onRename: (name: string) => void;
  onDelete: () => void;
}

export default function PageTab({ name, active, onClick, onRename, onDelete }: PageTabProps) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(name);

  const commit = () => {
    setEditing(false);
    if (draft.trim()) onRename(draft.trim());
    else setDraft(name);
  };

  return (
    <div
      onClick={onClick}
      onDoubleClick={() => { setEditing(true); setDraft(name); }}
      style={{
        padding: '6px 14px',
        cursor: 'pointer',
        borderBottom: active ? '2px solid var(--accent)' : '2px solid transparent',
        color: active ? 'var(--text)' : 'var(--text-dim)',
        fontSize: 13,
        userSelect: 'none',
        display: 'flex',
        alignItems: 'center',
        gap: 6,
        whiteSpace: 'nowrap',
      }}
    >
      {editing ? (
        <input
          autoFocus
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onBlur={commit}
          onKeyDown={(e) => {
            if (e.key === 'Enter') commit();
            if (e.key === 'Escape') setEditing(false);
          }}
          style={{
            background: 'var(--surface2)',
            color: 'var(--text)',
            border: 'none',
            outline: 'none',
            width: 80,
            fontSize: 13,
          }}
          onClick={(e) => e.stopPropagation()}
        />
      ) : (
        <span>{name}</span>
      )}
      {active && (
        <span
          onClick={(e) => { e.stopPropagation(); onDelete(); }}
          style={{ color: 'var(--text-dim)', fontSize: 10, cursor: 'pointer', marginLeft: 2 }}
          title="Delete page"
        >
          ✕
        </span>
      )}
    </div>
  );
}
