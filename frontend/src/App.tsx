import React, { useEffect, useState } from 'react';
import { LoadingOverlay } from './components/LoadingOverlay';
import { AuthGateOverlay } from './components/AuthGateOverlay';
import { HudOverlay } from './components/HudOverlay';
import { TouchControlsOverlay } from './components/TouchControlsOverlay';
import { BagAndCharacterModal } from './components/BagAndCharacterModal';
import { CharacterCreatorOverlay } from './components/CharacterCreatorOverlay';
import { WorldAndArenaOverlays } from './components/WorldAndArenaOverlays';
import { initializeTuTienGameEngine } from './engine/bootGameEngine';

export const App: React.FC = () => {
  const [bootError, setBootError] = useState<string | null>(null);
  const [bootAttempt, setBootAttempt] = useState(0);
  useEffect(() => {
    let active = true;
    setBootError(null);
    initializeTuTienGameEngine().catch((error) => {
      console.error('[TuTienGameEngine] Không khởi động được:', error);
      if (active) setBootError(error instanceof Error ? error.message : 'Không tải được trò chơi. Hãy kiểm tra kết nối rồi thử lại.');
    });
    return () => { active = false; };
  }, [bootAttempt]);

  return (
    <div id="app">
      <canvas id="game-canvas" />
      <LoadingOverlay bootError={bootError} onRetry={() => setBootAttempt((attempt) => attempt + 1)} />
      <AuthGateOverlay />
      <HudOverlay />
      <TouchControlsOverlay />
      <BagAndCharacterModal />
      <WorldAndArenaOverlays />
      <CharacterCreatorOverlay />
    </div>
  );
};

export default App;
