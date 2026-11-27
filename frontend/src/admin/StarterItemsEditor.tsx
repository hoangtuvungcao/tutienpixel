import React, { useState } from 'react';
import { PackagePlus, X } from 'lucide-react';

export function StarterItemsEditor({ items, value, onChange }: {
  items: Record<string, any>[];
  value: Record<string, number>;
  onChange: (value: Record<string, number>) => void;
}) {
  const [selected, setSelected] = useState('');
  const [qty, setQty] = useState(1);
  return <div className="full-field starter-editor">
    <label>Vật phẩm tân thủ</label>
    <div className="starter-rows">{Object.entries(value).map(([id, count]) => <div key={id}>
      <div><strong>{items.find(i => i.id === id)?.name || id}</strong><code>{id}</code></div>
      <input aria-label={`Số lượng ${id}`} type="number" min={1} max={1000000} required value={count} onChange={e => onChange({ ...value, [id]: Number(e.target.value) })} />
      <button className="icon-btn" aria-label={`Bỏ vật phẩm tân thủ ${id}`} type="button" onClick={() => { const next = { ...value }; delete next[id]; onChange(next); }}><X size={15} /></button>
    </div>)}</div>
    <div className="action-form">
      <label>Thêm vật phẩm<select value={selected} onChange={e => setSelected(e.target.value)}><option value="">Chọn vật phẩm…</option>{items.map(i => <option key={i.id} value={i.id}>{i.name || i.id}</option>)}</select></label>
      <label>Số lượng<input type="number" min={1} max={1000000} value={qty} onChange={e => setQty(Number(e.target.value))} /></label>
      <button className="btn" type="button" disabled={!selected || !Number.isInteger(qty) || qty < 1 || qty > 1000000} onClick={() => { onChange({ ...value, [selected]: qty }); setSelected(''); }}><PackagePlus size={15} /> Thêm</button>
    </div>
    <small className="muted">Vật phẩm được cấp khi tạo nhân vật mới. Lưu cấu hình để áp dụng.</small>
  </div>;
}
