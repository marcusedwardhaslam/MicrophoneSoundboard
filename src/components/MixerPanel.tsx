import { useStore } from '../store';
import { api } from '../invoke';

interface SliderProps {
  label: string;
  value: number;
  onChange: (v: number) => void;
}

function Slider({ label, value, onChange }: SliderProps) {
  return (
    <div style={{ marginBottom: 20 }}>
      <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: 6, fontSize: 12 }}>
        <span style={{ color: 'var(--text-dim)' }}>{label}</span>
        <span>{Math.round(value * 100)}%</span>
      </div>
      <input
        type="range"
        min={0}
        max={1}
        step={0.01}
        value={value}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        style={{ width: '100%', accentColor: 'var(--accent)' }}
      />
    </div>
  );
}

export default function MixerPanel() {
  const { config, micMuted, setMicMuted, refreshConfig } = useStore();

  if (!config) return null;

  const handleMicLevel = async (level: number) => {
    await api.setMicLevel(level);
    await refreshConfig();
  };

  const handleDuckFactor = async (factor: number) => {
    await api.setDuckFactor(factor);
    await refreshConfig();
  };

  const handleMasterLevel = async (level: number) => {
    await api.setMasterLevel(level);
    await refreshConfig();
  };

  const toggleMute = async () => {
    const next = !micMuted;
    await api.setMicMuted(next);
    setMicMuted(next);
  };

  return (
    <div style={{
      width: 220,
      minWidth: 220,
      background: 'var(--surface)',
      borderLeft: '1px solid var(--border)',
      padding: 16,
      display: 'flex',
      flexDirection: 'column',
    }}>
      <div style={{ fontWeight: 600, marginBottom: 20, fontSize: 13 }}>Mixer</div>
      <Slider label="Mic Level" value={config.mic_level} onChange={handleMicLevel} />
      <Slider label="Duck Factor" value={config.duck_factor} onChange={handleDuckFactor} />
      <Slider label="Master Output" value={config.master_level} onChange={handleMasterLevel} />
      <button
        onClick={toggleMute}
        style={{
          marginTop: 'auto',
          padding: '8px 0',
          background: micMuted ? 'var(--accent)' : 'var(--surface2)',
          color: 'var(--text)',
          border: 'none',
          borderRadius: 'var(--radius)',
          cursor: 'pointer',
          fontWeight: 600,
          fontSize: 13,
        }}
      >
        {micMuted ? 'Mic Muted' : 'Mute Mic'}
      </button>
    </div>
  );
}
