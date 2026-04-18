import { useStore } from "../store";

const nodeBox: React.CSSProperties = {
  background: "var(--surface2)",
  border: "1px solid var(--border)",
  borderRadius: "var(--radius)",
  padding: "8px 14px",
  textAlign: "center",
  minWidth: 0,
};

const nodeLabel: React.CSSProperties = {
  fontSize: 11,
  fontWeight: 600,
  color: "var(--text)",
  whiteSpace: "nowrap",
  overflow: "hidden",
  textOverflow: "ellipsis",
};

const nodeSub: React.CSSProperties = {
  fontSize: 9,
  color: "var(--text-dim)",
  marginTop: 2,
  whiteSpace: "nowrap",
  overflow: "hidden",
  textOverflow: "ellipsis",
};

const arrow: React.CSSProperties = {
  color: "var(--accent)",
  fontSize: 16,
  flexShrink: 0,
  alignSelf: "center",
  fontWeight: 700,
};

const mixBadge: React.CSSProperties = {
  background: "var(--accent-dim)",
  borderRadius: "var(--radius)",
  padding: "6px 12px",
  fontSize: 11,
  fontWeight: 600,
  color: "var(--text)",
  flexShrink: 0,
  alignSelf: "center",
  textAlign: "center",
};

export default function RoutingDiagram() {
  const { config, micMuted, playingButtonId } = useStore();

  if (!config) return null;

  const inputName = config.selected_input_device || "No device selected";
  const outputName = config.selected_output_device || "No output selected";
  const isPlaying = playingButtonId !== null;

  return (
    <div
      style={{
        padding: "10px 16px",
        background: "var(--bg)",
        borderBottom: "1px solid var(--border)",
      }}
    >
      <div
        style={{
          display: "flex",
          alignItems: "stretch",
          gap: 8,
        }}
      >
        {/* Voice input node */}
        <div
          style={{
            ...nodeBox,
            flex: 1,
            borderColor: micMuted ? "var(--accent)" : "var(--border)",
          }}
        >
          <div style={nodeLabel}>
            🎙️ {micMuted ? <s>{inputName}</s> : inputName}
          </div>
          <div style={nodeSub}>{micMuted ? "Voice Muted" : "Your Voice"}</div>
        </div>

        <div style={arrow}>→</div>

        {/* Mix node */}
        <div
          style={{
            ...mixBadge,
            background: isPlaying ? "var(--accent)" : "var(--accent-dim)",
            transition: "background 0.2s",
          }}
        >
          🔀 Mix
          <div
            style={{ fontSize: 9, fontWeight: 400, opacity: 0.8, marginTop: 1 }}
          >
            {isPlaying ? "♫ Playing clip" : "Voice + Clips"}
          </div>
        </div>

        <div style={arrow}>→</div>

        {/* Output node */}
        <div style={{ ...nodeBox, flex: 1 }}>
          <div style={nodeLabel}>🔊 {outputName}</div>
          <div style={nodeSub}>Combined Stream → Voice Chat</div>
        </div>

        <div style={arrow}>→</div>

        {/* Downstream consumer node */}
        <div
          style={{ ...nodeBox, flex: 1, borderStyle: "dashed", opacity: 0.7 }}
        >
          <div style={nodeLabel}>💬 Discord / Game / Stream</div>
          <div style={nodeSub}>Select virtual device as mic input</div>
        </div>
      </div>
    </div>
  );
}
