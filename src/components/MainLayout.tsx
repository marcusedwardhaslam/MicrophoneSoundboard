import Header from './Header';
import SoundboardPanel from './SoundboardPanel';
import MixerPanel from './MixerPanel';

export default function MainLayout() {
  return (
    <div style={{ display: 'flex', flexDirection: 'column', height: '100vh' }}>
      <Header />
      <div style={{ display: 'flex', flex: 1, overflow: 'hidden' }}>
        <SoundboardPanel />
        <MixerPanel />
      </div>
    </div>
  );
}
