import React from 'react';
import { createRoot } from 'react-dom/client';
import { AdminApp } from './AdminApp';
import './admin.css';
import './gameTheme.css';

class AdminBoundary extends React.Component<React.PropsWithChildren, { failed: boolean }> {
  state = { failed: false };
  static getDerivedStateFromError() { return { failed: true }; }
  render() {
    if (this.state.failed) return <main className="admin-fatal"><h1>Không tải được bảng quản trị</h1><p>Hãy tải lại trang để mở một phiên mới.</p><button onClick={() => location.reload()}>Tải lại trang</button></main>;
    return this.props.children;
  }
}

createRoot(document.getElementById('admin-root')!).render(<AdminBoundary><AdminApp /></AdminBoundary>);
