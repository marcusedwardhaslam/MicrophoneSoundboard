import { useStore } from '../store';
import { api } from '../invoke';
import PageTab from './PageTab';
import ButtonGrid from './ButtonGrid';

export default function SoundboardPanel() {
  const { config, activePageId, setActivePageId, refreshConfig } = useStore();

  if (!config) return null;

  const activePage = config.pages.find((p) => p.id === activePageId) ?? config.pages[0];

  const addPage = async () => {
    const prevIds = new Set(config.pages.map(p => p.id));
    await api.addPage('New Page');
    await refreshConfig();
    const newPage = useStore.getState().config?.pages.find(p => !prevIds.has(p.id));
    if (newPage) setActivePageId(newPage.id);
  };

  const renamePage = async (pageId: string, name: string) => {
    await api.renamePage(pageId, name);
    await refreshConfig();
  };

  const deletePage = async (pageId: string) => {
    if (config.pages.length <= 1) return;
    const remaining = config.pages.find((p) => p.id !== pageId);
    await api.deletePage(pageId);
    await refreshConfig();
    if (remaining) setActivePageId(remaining.id);
  };

  return (
    <div style={{ flex: 1, display: 'flex', flexDirection: 'column', overflow: 'hidden' }}>
      <div style={{
        display: 'flex',
        borderBottom: '1px solid var(--border)',
        background: 'var(--surface)',
        overflowX: 'auto',
        flexShrink: 0,
      }}>
        {config.pages.map((page) => (
          <PageTab
            key={page.id}
            name={page.name}
            active={page.id === activePage?.id}
            onClick={() => setActivePageId(page.id)}
            onRename={(name) => renamePage(page.id, name)}
            onDelete={() => deletePage(page.id)}
          />
        ))}
        <button
          onClick={addPage}
          style={{
            padding: '6px 12px',
            background: 'none',
            border: 'none',
            color: 'var(--text-dim)',
            cursor: 'pointer',
            fontSize: 18,
            lineHeight: 1,
            flexShrink: 0,
          }}
          title="Add page"
        >
          +
        </button>
      </div>
      <div style={{ flex: 1, overflowY: 'auto', padding: 16 }}>
        {activePage && <ButtonGrid page={activePage} />}
      </div>
    </div>
  );
}
