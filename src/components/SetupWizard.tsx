import { useState } from 'react';
import { api } from '../invoke';

interface Props {
  onComplete: () => void;
}

type Platform = 'mac' | 'windows' | 'linux';

function detectPlatform(): Platform {
  const ua = navigator.userAgent;
  if (ua.includes('Mac')) return 'mac';
  if (ua.includes('Win')) return 'windows';
  return 'linux';
}

const platform = detectPlatform();

const instructions: Record<Platform, { title: string; steps: string[]; canAutoInstall: boolean }> = {
  mac: {
    title: 'Install BlackHole',
    steps: [
      'Download BlackHole 2ch from existential.audio/blackhole',
      'Run the installer and follow the prompts',
      'Restart this app after installation',
    ],
    canAutoInstall: false,
  },
  windows: {
    title: 'Install VB-CABLE',
    steps: [
      'Download VB-CABLE from vb-audio.com/Cable',
      'Run VBCABLE_Setup_x64.exe as Administrator',
      'Restart this app after installation',
    ],
    canAutoInstall: false,
  },
  linux: {
    title: 'Set Up Virtual Microphone',
    steps: [
      'Click the button below to create a PipeWire virtual microphone',
      'Select "Soundboard Microphone" as your input device in Discord / Meet / Teams',
    ],
    canAutoInstall: true,
  },
};

export default function SetupWizard({ onComplete }: Props) {
  const [status, setStatus] = useState<'idle' | 'working' | 'error'>('idle');
  const [error, setError] = useState('');
  const info = instructions[platform];

  const autoInstall = async () => {
    setStatus('working');
    setError('');
    try {
      await api.setupLinuxDevice();
      const ok = await api.checkVirtualDevice();
      if (ok) {
        onComplete();
      } else {
        setStatus('error');
        setError('Virtual device created but not yet detected. Try restarting the app.');
      }
    } catch (e) {
      setStatus('error');
      setError(String(e));
    }
  };

  const recheck = async () => {
    setError('');
    const ok = await api.checkVirtualDevice();
    if (ok) {
      onComplete();
    } else {
      setStatus('error');
      setError('Virtual device still not detected. Check the installation steps above.');
    }
  };

  return (
    <div style={{
      display: 'flex',
      alignItems: 'center',
      justifyContent: 'center',
      height: '100vh',
      padding: 32,
      background: 'var(--bg)',
    }}>
      <div style={{
        maxWidth: 460,
        background: 'var(--surface)',
        borderRadius: 8,
        padding: 32,
        border: '1px solid var(--border)',
      }}>
        <h2 style={{ marginBottom: 16, color: 'var(--accent)', fontSize: 20 }}>
          {info.title}
        </h2>
        <p style={{ marginBottom: 16, color: 'var(--text-dim)', fontSize: 14, lineHeight: 1.5 }}>
          A virtual audio device is required so that Discord, Meet, and Teams can receive
          your mic and soundboard audio.
        </p>
        <ol style={{ paddingLeft: 20, marginBottom: 24 }}>
          {info.steps.map((s, i) => (
            <li key={i} style={{ marginBottom: 8, fontSize: 14, lineHeight: 1.5 }}>{s}</li>
          ))}
        </ol>
        {error && (
          <p style={{ color: 'var(--accent)', fontSize: 13, marginBottom: 12 }}>{error}</p>
        )}
        <div style={{ display: 'flex', gap: 12 }}>
          {info.canAutoInstall && (
            <button
              onClick={autoInstall}
              disabled={status === 'working'}
              style={{
                padding: '8px 20px',
                background: 'var(--accent)',
                border: 'none',
                borderRadius: 'var(--radius)',
                color: '#fff',
                cursor: status === 'working' ? 'not-allowed' : 'pointer',
                fontWeight: 600,
                opacity: status === 'working' ? 0.7 : 1,
              }}
            >
              {status === 'working' ? 'Creating…' : 'Create Virtual Mic'}
            </button>
          )}
          <button
            onClick={recheck}
            style={{
              padding: '8px 20px',
              background: 'var(--surface2)',
              border: '1px solid var(--border)',
              borderRadius: 'var(--radius)',
              color: 'var(--text)',
              cursor: 'pointer',
            }}
          >
            I've Installed It — Continue
          </button>
        </div>
      </div>
    </div>
  );
}
