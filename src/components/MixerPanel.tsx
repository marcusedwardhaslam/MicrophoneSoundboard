import { useStore } from "../store";
import { api } from "../invoke";

interface SliderProps {
  label: string;
  hint?: string;
  value: number;
  onChange: (v: number) => void;
}

function Slider({ label, hint, value, onChange }: SliderProps) {
  return (
    <div style={{ marginBottom: 16 }}>
      <div
        style={{
          display: "flex",
          justifyContent: "space-between",
          marginBottom: 4,
          fontSize: 12,
        }}
      >
        <span style={{ color: "var(--text)" }}>{label}</span>
        <span style={{ color: "var(--text-dim)" }}>
          {Math.round(value * 100)}%
        </span>
      </div>
      {hint && (
        <div
          style={{
            fontSize: 10,
            color: "var(--text-dim)",
            marginBottom: 6,
            lineHeight: 1.3,
          }}
        >
          {hint}
        </div>
      )}
      <input
        type="range"
        min={0}
        max={1}
        step={0.01}
        value={value}
        onChange={(e) => onChange(parseFloat(e.target.value))}
        style={{ width: "100%", accentColor: "var(--accent)" }}
      />
    </div>
  );
}

function SectionLabel({ children }: { children: React.ReactNode }) {
  return (
    <div
      style={{
        fontSize: 10,
        fontWeight: 700,
        textTransform: "uppercase",
        letterSpacing: "0.5px",
        color: "var(--text-dim)",
        marginBottom: 12,
        paddingBottom: 6,
        borderBottom: "1px solid var(--border)",
      }}
    >
      {children}
    </div>
  );
}

export default function MixerPanel() {
  const { config, micMuted, setMicMuted, outputDevices, refreshConfig } =
    useStore();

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

  const handleMonitorVolume = async (level: number) => {
    await api.setMonitorVolume(level);
    await refreshConfig();
  };

  const handleMonitorDevice = async (name: string) => {
    await api.setMonitorDevice(name);
    await refreshConfig();
  };

  const toggleMute = async () => {
    const next = !micMuted;
    await api.setMicMuted(next);
    setMicMuted(next);
  };

  return (
    <div
      style={{
        width: 230,
        minWidth: 230,
        background: "var(--surface)",
        borderLeft: "1px solid var(--border)",
        padding: 16,
        display: "flex",
        flexDirection: "column",
        gap: 0,
        overflowY: "auto",
      }}
    >
      {/* Voice chat output section */}
      <SectionLabel>Voice Chat Output</SectionLabel>
      <Slider
        label="Your Voice"
        hint="Volume of your voice in the combined stream"
        value={config.mic_level}
        onChange={handleMicLevel}
      />
      <Slider
        label="Voice During Clips"
        hint={`Your voice level while a clip plays — ${Math.round(config.duck_factor * 100)}% means ${config.duck_factor >= 0.95 ? "no change" : config.duck_factor <= 0.05 ? "silent" : "quieter"}`}
        value={config.duck_factor}
        onChange={handleDuckFactor}
      />
      <Slider
        label="Combined Level"
        hint="Master volume of everything sent to voice chat"
        value={config.master_level}
        onChange={handleMasterLevel}
      />
      <button
        onClick={toggleMute}
        style={{
          padding: "7px 0",
          marginBottom: 20,
          background: micMuted ? "var(--accent)" : "var(--surface2)",
          color: "var(--text)",
          border: "none",
          borderRadius: "var(--radius)",
          cursor: "pointer",
          fontWeight: 600,
          fontSize: 12,
        }}
      >
        {micMuted ? "🔇 Voice Muted" : "🎙️ Mute Voice"}
      </button>

      {/* Self-listen section */}
      <SectionLabel>Self-listen</SectionLabel>
      <div style={{ marginBottom: 16 }}>
        <div
          style={{ fontSize: 10, color: "var(--text-dim)", marginBottom: 4 }}
        >
          Output Device
        </div>
        <select
          style={{
            background: "var(--surface2)",
            color: "var(--text)",
            border: "1px solid var(--border)",
            borderRadius: "var(--radius)",
            padding: "4px 8px",
            fontSize: 12,
            width: "100%",
            cursor: "pointer",
          }}
          value={config.selected_monitor_device}
          onChange={(e) => handleMonitorDevice(e.target.value)}
        >
          <option value="">— System default —</option>
          {outputDevices.map((d) => (
            <option key={d.name} value={d.name}>
              {d.name}
              {d.is_default ? " (default)" : ""}
            </option>
          ))}
        </select>
      </div>
      <Slider
        label="Playback Volume"
        hint="How loud you hear clips on your own speakers"
        value={config.monitor_volume}
        onChange={handleMonitorVolume}
      />
    </div>
  );
}
