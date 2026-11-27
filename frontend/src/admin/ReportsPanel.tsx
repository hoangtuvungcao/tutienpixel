import React, { useState } from 'react';
import { CheckCheck, Flag, Search, Undo2, X } from 'lucide-react';

export function ReportsPanel({ reports, ask, busy }: {
  reports: Record<string, any>[];
  ask: (value: any) => void;
  busy: boolean;
}) {
  const [query, setQuery] = useState('');
  const [status, setStatus] = useState('open');
  const [page, setPage] = useState(1);
  const names: Record<string, string> = { open: 'Chờ xử lý', resolved: 'Đã xử lý', dismissed: 'Đã bỏ qua' };
  const filtered = reports.filter(r => (status === 'all' || r.status === status) && `${r.targetId} ${r.reporterId} ${r.reason} ${r.message}`.toLocaleLowerCase('vi').includes(query.toLocaleLowerCase('vi')));
  const pages = Math.max(1, Math.ceil(filtered.length / 12));
  const actualPage = Math.min(page, pages);
  return <section className="panel">
    <header className="panel-heading"><div><h2>Báo cáo từ cộng đồng <span className="count-pill">{reports.length}</span></h2><p>Xem nội dung, đối chiếu tài khoản và ghi nhận kết quả xử lý</p></div><Flag size={21} /></header>
    <div className="filters">
      <div className="search-box"><Search size={17} /><input aria-label="Tìm báo cáo" placeholder="Tìm người gửi, đối tượng, nội dung…" value={query} onChange={e => { setQuery(e.target.value); setPage(1); }} /></div>
      <select aria-label="Lọc báo cáo" value={status} onChange={e => { setStatus(e.target.value); setPage(1); }}><option value="all">Tất cả trạng thái</option>{Object.entries(names).map(([id, name]) => <option value={id} key={id}>{name}</option>)}</select>
    </div>
    {filtered.length ? <div className="table-scroll"><table><thead><tr><th>Thời gian & người gửi</th><th>Nội dung báo cáo</th><th>Trạng thái</th><th>Xử lý</th></tr></thead><tbody>{filtered.slice((actualPage - 1) * 12, actualPage * 12).map(r => <tr key={r.id}>
      <td><span>{new Date(r.at).toLocaleString('vi-VN')}</span><small className="table-sub">Người gửi: <code>{r.reporterId}</code></small></td>
      <td><strong>{r.reason}</strong><p>{r.message || 'Không có nội dung bổ sung.'}</p><small className="table-sub">Đối tượng: <code>{r.targetId}</code></small>{r.resolution && <small className="table-sub">Kết quả: {r.resolution}</small>}</td>
      <td><span className={`badge ${r.status === 'open' ? 'red' : 'green'}`}>{names[r.status] || r.status}</span></td>
      <td><div className="row-actions">{r.status === 'open' ? <><button className="btn small" disabled={busy} onClick={() => ask({ title: 'Đánh dấu đã xử lý báo cáo?', description: 'Ghi nhận rằng báo cáo này đã được xem xét và xử lý.', endpoint: `reports/${r.id}`, payload: { status: 'resolved' } })}><CheckCheck size={14} /> Đã xử lý</button><button className="btn small" disabled={busy} onClick={() => ask({ title: 'Bỏ qua báo cáo?', description: 'Báo cáo sẽ được đánh dấu đã bỏ qua và vẫn được lưu để đối chiếu.', endpoint: `reports/${r.id}`, payload: { status: 'dismissed' } })}><X size={14} /> Bỏ qua</button></> : <button className="btn small" disabled={busy} onClick={() => ask({ title: 'Mở lại báo cáo?', description: 'Đưa báo cáo trở lại danh sách chờ xử lý.', endpoint: `reports/${r.id}`, payload: { status: 'open' } })}><Undo2 size={14} /> Mở lại</button>}</div></td>
    </tr>)}</tbody></table></div> : <div className="empty"><div className="empty-icon"><Flag size={25} /></div><h3>Không có báo cáo phù hợp</h3><p>Báo cáo của người chơi sẽ được lưu tại đây để quản trị viên xem xét.</p></div>}
    <div className="pager"><span>{filtered.length} báo cáo phù hợp</span><div><button className="btn small" disabled={actualPage <= 1} onClick={() => setPage(actualPage - 1)}>Trước</button><span>{actualPage} / {pages}</span><button className="btn small" disabled={actualPage >= pages} onClick={() => setPage(actualPage + 1)}>Sau</button></div></div>
  </section>;
}
