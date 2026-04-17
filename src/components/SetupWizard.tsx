interface Props { onComplete: () => void; }
export default function SetupWizard({ onComplete }: Props) {
  return <div style={{ padding: 32 }}><button onClick={onComplete}>Skip Setup</button></div>;
}
