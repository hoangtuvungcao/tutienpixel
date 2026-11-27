import React from "react";

export const LoadingOverlay: React.FC<{ bootError?: string | null; onRetry?: () => void }> = ({ bootError, onRetry }) => {
  return (
    <div id="loading" className={bootError ? 'failed' : undefined} role={bootError ? 'alert' : undefined}>
    <div className="load-box">
      <h1>Tu Tiên Pixel</h1>
      <p id="load-phase">{bootError ? 'Không thể khởi động trò chơi.' : 'Đang khai mở Tiên Đồ…'}</p>
      <div id="load-bar" role="progressbar" aria-labelledby="load-phase">
        <div id="load-bar-fill"></div>
      </div>
      <div className="load-meta">
        <span id="load-pct">0%</span>
        <span id="load-detail">{bootError || ''}</span>
      </div>
      <p id="load-tip"></p>
      {bootError && <button type="button" onClick={onRetry}>Thử lại</button>}
    </div>
  </div>
  );
};
