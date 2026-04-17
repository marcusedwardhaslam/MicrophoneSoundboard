import { useStore } from '../store';
import { api } from '../invoke';

const selectStyle: React.CSSProperties = {
  background: 'var(--surface2)',
  color: 'var(--text)',
  border: '1px solid var(--border)',
  borderRadius: 'var(--radius)',
  padding: '4px 8px',
  fontSize: 13,
  minWidth: 200,
  cursor: 'pointer',
};

const labelStyle: React.CSSProperties = {
  fontSize: 11,
  color: 'var(--text-dim)',
  marginBottom: 2,
};

export default function Header() {
  const { config, inputDevices, outputDevices, refreshConfig } = useStore();

  if (!config) return null;

  const handleInput = async (name: string) => {
    await api.setInputDevice(name);
    await refreshConfig();
  };

  const handleOutput = async (name: string) => {
    await api.setOutputDevice(name);
    await refreshConfig();
  };

  return (
    <div style={{
      display: 'flex',
      gap: 24,
      padding: '10px 16px',
      background: 'var(--surface)',
      borderBottom: '1px solid var(--border)',
      alignItems: 'flex-end',
    }}>
      <div>
        <div style={labelStyle}>Microphone (Input)</div>
        <select
          style={selectStyle}
          value={config.selected_input_device}
          onChange={(e) => handleInput(e.target.value)}
        >
          <option value="">— Select mic —</option>
          {inputDevices.map((d) => (
            <option key={d.name} value={d.name}>
              {d.name}{d.is_default ? ' (default)' : ''}
            </option>
          ))}
        </select>
      </div>
      <div>
        <div style={labelStyle}>Virtual Output Device</div>
        <select
          style={selectStyle}
          value={config.selected_output_device}
          onChange={(e) => handleOutput(e.target.value)}
        >
          <option value="">— Select virtual device —</option>
          {outputDevices.map((d) => (
            <option key={d.name} value={d.name}>
              {d.name}{d.is_default ? ' (default)' : ''}
            </option>
          ))}
        </select>
      </div>
    </div>
  );
}
