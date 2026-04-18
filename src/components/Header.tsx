import { useStore } from "../store";
import { api } from "../invoke";

const selectStyle: React.CSSProperties = {
  background: "var(--surface2)",
  color: "var(--text)",
  border: "1px solid var(--border)",
  borderRadius: "var(--radius)",
  padding: "4px 8px",
  fontSize: 12,
  width: "100%",
  cursor: "pointer",
};

const labelStyle: React.CSSProperties = {
  fontSize: 10,
  color: "var(--text-dim)",
  marginBottom: 2,
  textTransform: "uppercase",
  letterSpacing: "0.5px",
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
    <div
      style={{
        display: "flex",
        gap: 16,
        padding: "8px 16px",
        background: "var(--surface)",
        borderBottom: "1px solid var(--border)",
        alignItems: "flex-end",
      }}
    >
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={labelStyle}>Your Voice (Input Device)</div>
        <select
          style={selectStyle}
          value={config.selected_input_device}
          onChange={(e) => handleInput(e.target.value)}
        >
          <option value="">— Select mic —</option>
          {inputDevices.map((d) => (
            <option key={d.name} value={d.name}>
              {d.name}
              {d.is_default ? " (default)" : ""}
            </option>
          ))}
        </select>
      </div>
      <div style={{ flex: 1, minWidth: 0 }}>
        <div style={labelStyle}>Virtual Output (for voice chat)</div>
        <select
          style={selectStyle}
          value={config.selected_output_device}
          onChange={(e) => handleOutput(e.target.value)}
        >
          <option value="">— Select virtual device —</option>
          {outputDevices.map((d) => (
            <option key={d.name} value={d.name}>
              {d.name}
              {d.is_default ? " (default)" : ""}
            </option>
          ))}
        </select>
      </div>
    </div>
  );
}
