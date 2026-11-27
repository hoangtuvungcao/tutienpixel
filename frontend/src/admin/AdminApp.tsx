import React, { useCallback, useEffect, useRef, useState } from 'react';
import { Activity, ArrowDownToLine, ArrowLeft, ArrowRight, ArrowUpRight, Boxes, Check, CheckCircle2, ChevronRight, CircleHelp, Clock3, Coins, Database, ExternalLink, Gift, Globe2, History, LayoutDashboard, Loader2, LockKeyhole, LogOut, Menu, Package, RefreshCw, Search, Settings2, ShieldCheck, ShieldOff, Sparkles, Flag, Megaphone, Swords, Users, Wifi, X, } from 'lucide-react';
import { createAdminApi, downloadCsv } from './adminApi';
import { ReportsPanel } from './ReportsPanel';
import { StarterItemsEditor } from './StarterItemsEditor';
type Row = Record<string, any>;
type Tab = 'overview' | 'players' | 'items' | 'giftcodes' | 'world' | 'reports' | 'config' | 'history';
type Confirm = {
    title: string;
    description: string;
    endpoint: string;
    payload?: Row;
    method?: string;
    danger?: boolean;
};
const NAV = [
    { id: 'overview', label: 'Tổng quan', icon: LayoutDashboard, group: 'ĐIỀU HÀNH' },
    { id: 'players', label: 'Người chơi', icon: Users },
    { id: 'items', label: 'Vật phẩm', icon: Boxes },
    { id: 'giftcodes', label: 'Giftcode', icon: Gift },
    { id: 'reports', label: 'Báo cáo vi phạm', icon: Flag },
    { id: 'world', label: 'Thế giới', icon: Globe2, group: 'HỆ THỐNG' },
    { id: 'config', label: 'Cấu hình server', icon: Settings2 },
    { id: 'history', label: 'Nhật ký quản trị', icon: History },
] as const;
const num = (v: unknown) => new Intl.NumberFormat('vi-VN', { maximumFractionDigits: 2 }).format(Number(v) || 0);
const when = (v: any) => {
    if (!v)
        return '—';
    const d = new Date(typeof v === 'number' && v < 1e12 ? v * 1000 : v);
    return Number.isNaN(d.getTime()) ? '—' : d.toLocaleString('vi-VN');
};
const arr = (v: any): Row[] => Array.isArray(v) ? v : v && typeof v === 'object' ? Object.entries(v).map(([id, value]) => ({ id, ...(typeof value === 'object' ? value as Row : { name: value }) })) : [];
const playerId = (p: Row) => String(p.accountId ?? p.account_id ?? p.userId ?? p.id);
const message = (error: unknown) => error instanceof Error ? error.message : 'Không thể hoàn tất yêu cầu. Hãy thử lại.';
function GameSeal() {
    return <img className="game-seal" src="/assets/logos/auth-seal.svg" width="120" height="120" alt="" aria-hidden="true" decoding="async"/>;
}
function Empty({ text = 'Chưa có dữ liệu', detail = 'Dữ liệu sẽ xuất hiện khi có hoạt động trong game.' }: {
    text?: string;
    detail?: string;
}) {
    return <div className="empty"><div className="empty-icon"><Database size={25}/></div><h3>{text}</h3><p>{detail}</p></div>;
}
function Badge({ children, tone = '' }: React.PropsWithChildren<{
    tone?: string;
}>) {
    return <span className={`badge ${tone}`}>{children}</span>;
}
function Pager({ page, count, onChange }: {
    page: number;
    count: number;
    onChange: (page: number) => void;
}) {
    const pages = Math.max(1, Math.ceil(count / 12));
    useEffect(() => { if (page > pages) onChange(pages); }, [page, pages, onChange]);
    return <div className="pager"><span>{count ? `${(page - 1) * 12 + 1}–${Math.min(page * 12, count)}` : '0'} trên {num(count)} kết quả</span><div><button className="icon-btn" aria-label="Trang trước" disabled={page <= 1} onClick={() => onChange(page - 1)}><ArrowLeft size={16}/></button><span>Trang {page} / {pages}</span><button className="icon-btn" aria-label="Trang sau" disabled={page >= pages} onClick={() => onChange(page + 1)}><ArrowRight size={16}/></button></div></div>;
}
function Modal({ title, subtitle, children, onClose }: React.PropsWithChildren<{
    title: string;
    subtitle?: string;
    onClose: () => void;
}>) {
    const ref = useRef<HTMLDivElement>(null);
    const closeRef = useRef(onClose);
    closeRef.current = onClose;
    useEffect(() => {
        const previous = document.activeElement as HTMLElement;
        const focusable = () => Array.from(ref.current?.querySelectorAll<HTMLElement>('button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex="0"]') || []);
        focusable()[0]?.focus();
        const onKey = (e: KeyboardEvent) => {
            if (e.key === 'Escape') {
                e.preventDefault();
                closeRef.current();
            }
            if (e.key === 'Tab') {
                const list = focusable(), first = list[0], last = list[list.length - 1];
                if (e.shiftKey && document.activeElement === first) {
                    e.preventDefault();
                    last?.focus();
                }
                else if (!e.shiftKey && document.activeElement === last) {
                    e.preventDefault();
                    first?.focus();
                }
            }
        };
        document.addEventListener('keydown', onKey);
        const old = document.body.style.overflow;
        document.body.style.overflow = 'hidden';
        return () => { document.removeEventListener('keydown', onKey); document.body.style.overflow = old; previous?.focus(); };
    }, []);
    return <div className="modal-backdrop" onMouseDown={e => { if (e.target === e.currentTarget)
        onClose(); }}><div className="modal" ref={ref} role="dialog" aria-modal="true" aria-label={title}><header className="modal-heading"><div><span className="eyebrow">TU TIÊN PIXEL / QUẢN TRỊ</span><h2>{title}</h2>{subtitle && <p>{subtitle}</p>}</div><button className="icon-btn" aria-label="Đóng cửa sổ" onClick={onClose}><X size={19}/></button></header>{children}</div></div>;
}
export function AdminApp() {
    const token = useRef('');
    const revision = useRef(0);
    const [authenticated, setAuthenticated] = useState(false);
    const [key, setKey] = useState('');
    const [loginError, setLoginError] = useState('');
    const [tab, setTab] = useState<Tab>('overview');
    const [mobileMenu, setMobileMenu] = useState(false);
    const [loading, setLoading] = useState(false);
    const [busy, setBusy] = useState(false);
    const [error, setError] = useState('');
    const [toast, setToast] = useState('');
    const [updated, setUpdated] = useState<Date | null>(null);
    const [autoRefresh, setAutoRefresh] = useState(false);
    const [overview, setOverview] = useState<Row>({});
    const [catalog, setCatalog] = useState<Row>({});
    const [players, setPlayers] = useState<Row[]>([]);
    const [gifts, setGifts] = useState<Row[]>([]);
    const [history, setHistory] = useState<Row[]>([]);
    const [world, setWorld] = useState<Row>({});
    const [reports, setReports] = useState<Row[]>([]);
    const [announcement, setAnnouncement] = useState('');
    const [config, setConfig] = useState<Row | null>(null);
    const [configOriginal, setConfigOriginal] = useState('');
    const [query, setQuery] = useState('');
    const [filter, setFilter] = useState('all');
    const [page, setPage] = useState(1);
    const [detail, setDetail] = useState<Row | null>(null);
    const [playerTab, setPlayerTab] = useState('actions');
    const [confirm, setConfirm] = useState<Confirm | null>(null);
    const [reason, setReason] = useState('');
    const [giftEditor, setGiftEditor] = useState<Row | null>(null);
    const [editingGiftCode, setEditingGiftCode] = useState<string | null>(null);
    const [giftItem, setGiftItem] = useState('');
    const [giftQty, setGiftQty] = useState(1);
    const [grant, setGrant] = useState({ currency: 'stones', currencyMode: 'grant', itemMode: 'grant', amount: 100, itemId: '', qty: 1, mapId: '', realm: '' });
    const logout = useCallback(() => {
        token.current = '';
        revision.current++;
        setAuthenticated(false);
        setKey('');
        setDetail(null);
        setConfirm(null);
        setGiftEditor(null);
        setPlayers([]);
        setCatalog({});
        setHistory([]);
        setWorld({});
        setReports([]);
        setGifts([]);
        setConfig(null);
        setOverview({});
        setBusy(false);
        setLoading(false);
        setError('');
        setUpdated(null);
    }, []);
    const api = useCallback(createAdminApi(() => token.current, logout), [logout]);
    const refresh = useCallback(async (quiet = false) => {
        const current = ++revision.current;
        if (!quiet)
            setLoading(true);
        setError('');
        try {
            const requests: Promise<any>[] = [api('overview'), api('catalog')];
            if (['overview', 'players', 'items'].includes(tab))
                requests.push(api('characters'));
            if (tab === 'overview' || tab === 'history')
                requests.push(api('history'));
            if (tab === 'giftcodes')
                requests.push(api('giftcodes'));
            if (tab === 'world')
                requests.push(api('world'));
            if (tab === 'reports')
                requests.push(api('reports'));
            if (tab === 'config')
                requests.push(api('server-config'));
            const results = await Promise.all(requests);
            if (current !== revision.current)
                return;
            setOverview(results.shift());
            setCatalog(results.shift());
            if (['overview', 'players', 'items'].includes(tab))
                setPlayers(arr(results.shift()?.characters));
            if (tab === 'overview' || tab === 'history') {
                const v = results.shift();
                setHistory(arr(v?.history ?? v?.entries));
            }
            if (tab === 'giftcodes')
                setGifts(arr(results.shift()?.giftcodes));
            if (tab === 'world')
                setWorld(results.shift());
            if (tab === 'reports')
                setReports(arr(results.shift()?.reports));
            if (tab === 'config') {
                const r = results.shift();
                const cfg = r.config || r;
                setConfig(cfg);
                setConfigOriginal(JSON.stringify(cfg));
            }
            setUpdated(new Date());
        }
        catch (e) {
            if (current === revision.current && (e as Error).name !== 'AbortError')
                setError(message(e));
        }
        finally {
            if (current === revision.current)
                setLoading(false);
        }
    }, [api, tab]);
    useEffect(() => { if (authenticated)
        void refresh(); }, [authenticated, refresh]);
    useEffect(() => {
        if (!autoRefresh || !authenticated || tab === 'config' || detail || giftEditor || confirm)
            return;
        const id = setInterval(() => void refresh(true), 30000);
        return () => clearInterval(id);
    }, [autoRefresh, authenticated, refresh, tab, detail, giftEditor, confirm]);
    useEffect(() => { if (toast) {
        const id = setTimeout(() => setToast(''), 5000);
        return () => clearTimeout(id);
    } }, [toast]);
    useEffect(() => { setPage(1); }, [query, filter, tab]);
    function navigate(next: Tab) {
        if (next === tab) { setMobileMenu(false); return; }
        if (tab === 'config' && config && JSON.stringify(config) !== configOriginal && !window.confirm('Cấu hình chưa lưu. Bạn muốn rời trang và bỏ các thay đổi này?'))
            return;
        revision.current++;
        setTab(next);
        setQuery('');
        setFilter('all');
        setMobileMenu(false);
        setError('');
    }
    async function login(e: React.FormEvent) {
        e.preventDefault();
        setBusy(true);
        setLoginError('');
        token.current = key.trim();
        try {
            const data = await api('overview');
            setOverview(data);
            setAuthenticated(true);
            setKey('');
        }
        catch (e) {
            token.current = '';
            setLoginError(message(e));
        }
        finally {
            setBusy(false);
        }
    }
    async function openPlayer(p: Row) {
        setBusy(true);
        setError('');
        try {
            const d = await api(`characters/${encodeURIComponent(playerId(p))}`);
            setDetail(d);
            setPlayerTab('actions');
        }
        catch (e) {
            if ((e as Error).name !== 'AbortError')
                setError(message(e));
        }
        finally {
            setBusy(false);
        }
    }
    function ask(value: Confirm) { setReason(''); setConfirm(value); }
    async function execute(e: React.FormEvent) {
        e.preventDefault();
        if (!confirm || busy)
            return;
        setBusy(true);
        setError('');
        try {
            const result = await api(confirm.endpoint, confirm.payload === undefined ? undefined : { ...confirm.payload, reason: reason.trim() }, confirm.method);
            setToast(result.auditRecorded === false ? 'Thay đổi đã lưu, nhưng máy chủ chưa ghi được nhật ký. Vui lòng kiểm tra kho dữ liệu.' : 'Đã lưu thay đổi thành công.');
            setConfirm(null);
            setGiftEditor(null);
            if (confirm.endpoint === 'announcement')
                setAnnouncement('');
            await refresh(true);
            if (detail && confirm.endpoint.startsWith('characters/')) {
                setDetail(await api(`characters/${encodeURIComponent(playerId(detail.character))}`));
            }
        }
        catch (e) {
            if ((e as Error).name !== 'AbortError')
                setError(message(e));
        }
        finally {
            setBusy(false);
        }
    }
    function updateConfig(section: string, field: string, value: string) {
        setConfig(previous => previous ? { ...previous, [section]: { ...previous[section], [field]: ['realm', 'map_id'].includes(field) ? value : Number(value) } } : previous);
    }
    const items = arr(catalog.items);
    const maps = arr(catalog.maps);
    const realms = arr(catalog.realms);
    const findName = (data: Row[], id: any) => data.find(v => String(v.id) === String(id))?.name || id || '—';
    const player = detail?.character;
    const save = player?.data || {};
    const endpoint = player ? `characters/${encodeURIComponent(playerId(player))}` : '';
    const search = (row: Row) => Object.values(row).filter(v => typeof v !== 'object').join(' ').toLocaleLowerCase('vi').includes(query.toLocaleLowerCase('vi'));
    const filteredPlayers = players.filter(search).filter(p => filter === 'all' || (filter === 'online' ? p.online : filter === 'banned' ? p.banned : !p.online));
    const filteredItems = items.filter(search).filter(i => filter === 'all' || (i.kind || i.type || 'other') === filter);
    const filteredGifts = gifts.filter(search).filter(g => filter === 'all' || (filter === 'active' ? g.active !== false && (!g.expiresAt || Number(g.expiresAt) > Date.now()) : g.active === false || g.expiresAt && Number(g.expiresAt) <= Date.now()));
    const filteredHistory = history.filter(h => `${h.action} ${h.target} ${h.reason} ${JSON.stringify(h.details || {})}`.toLocaleLowerCase('vi').includes(query.toLocaleLowerCase('vi')));
    const rows = <T,>(values: T[]) => values.slice((page - 1) * 12, page * 12);
    const recent = history.slice(0, 5);
    const currencies: Record<string, string> = { stones: 'Linh thạch', exp: 'Kinh nghiệm' };
    if (!authenticated)
        return <div className="login-page"><div className="login-ornament" aria-hidden="true"/><header className="login-top"><a href="/" className="brand"><span className="brand-mark"><GameSeal/></span><span>Tu Tiên <b>Pixel</b><small>TRUNG TÂM QUẢN TRỊ</small></span></a><a className="text-link" href="/">Về trò chơi <ArrowUpRight size={15}/></a></header><main className="login-layout"><section className="login-story"><div className="section-tag"><span className="status-dot"/> KHÔNG GIAN ĐIỀU HÀNH</div><h1>Tu Tiên Pixel<br /><em>Trung tâm quản trị</em></h1><p>Chăm sóc cộng đồng, quản lý tài nguyên và vận hành thế giới Tu Tiên Pixel từ một nơi duy nhất.</p><div className="login-benefits"><span><Users size={18}/> Quản lý người chơi</span><span><Gift size={18}/> Phần thưởng & giftcode</span><span><Activity size={18}/> Theo dõi vận hành</span></div><div className="login-footnote"><ShieldCheck size={19}/><span>Truy cập riêng cho người vận hành.<br /><small>Mọi thay đổi quản trị được ghi nhận trong nhật ký.</small></span></div></section><section className="login-card"><div className="login-symbol"><GameSeal/></div><span className="eyebrow">CHÀO MỪNG TRỞ LẠI</span><h2>Đăng nhập quản trị</h2><p>Nhập khóa quản trị của máy chủ để bắt đầu phiên làm việc.</p><form onSubmit={login}><label htmlFor="admin-token">Khóa quản trị <span>ADMIN_TOKEN</span></label><input id="admin-token" aria-label="ADMIN_TOKEN" type="password" autoComplete="off" placeholder="Nhập khóa quản trị của bạn" minLength={32} maxLength={512} required value={key} onChange={e => setKey(e.target.value)}/>{loginError && <div className="inline-error" role="alert">{loginError}</div>}<button className="btn primary login-submit" disabled={busy}>{busy ? <Loader2 size={17} className="spin"/> : <ShieldCheck size={17}/>} {busy ? 'Đang xác thực…' : 'Mở bảng điều khiển'}<ArrowRight size={17}/></button></form><div className="login-security"><LockKeyhole size={14}/><span>Khóa chỉ được giữ trong bộ nhớ của trang và xóa khi tải lại hoặc đăng xuất.</span></div><div className="login-server"><span className="status-dot"/> Máy chủ hiện tại <code>{location.host}</code></div></section></main><footer className="login-bottom"><span>TU TIÊN PIXEL · QUẢN TRỊ TIÊN GIỚI</span><span>Vận hành chỉn chu. Trải nghiệm trọn vẹn.</span></footer></div>;
    return <div className="admin-layout">
    {mobileMenu && <button className="sidebar-scrim" aria-label="Đóng menu" onClick={() => setMobileMenu(false)}/>}
    <aside className={`sidebar ${mobileMenu ? 'open' : ''}`}><a href="/admin" className="brand"><span className="brand-mark"><GameSeal/></span><span>Tu Tiên <b>Pixel</b><small>QUẢN TRỊ TIÊN GIỚI</small></span></a><div className="workspace-chip"><span className="workspace-icon"><Globe2 size={17}/></span><div><strong>Thế giới tu tiên</strong><span>Máy chủ hiện tại</span></div><span className="status-dot"/></div><nav aria-label="Điều hướng quản trị">{NAV.map(item => <React.Fragment key={item.id}>{'group' in item && item.group && <div className="nav-group">{item.group}</div>}<button data-admin-nav={item.id} className={`nav-item ${tab === item.id ? 'active' : ''}`} aria-current={tab === item.id ? 'page' : undefined} onClick={() => navigate(item.id)}><item.icon size={19}/><span>{item.label}</span>{item.id === 'players' && <span className="nav-count">{num(overview.characters)}</span>}{tab === item.id && <span className="nav-indicator"/>}</button></React.Fragment>)}</nav><div className="sidebar-bottom"><div className="secure-note"><ShieldCheck size={20}/><div><strong>Phiên quản trị bảo mật</strong><span>Khóa chỉ lưu trong bộ nhớ</span></div></div><a href="/" target="_blank" rel="noopener noreferrer" className="nav-item"><ExternalLink size={18}/><span>Mở trò chơi</span><ArrowUpRight size={15}/></a><button className="nav-item logout" onClick={logout}><LogOut size={18}/><span>Đăng xuất</span></button><div className="sidebar-version">TU TIÊN PIXEL <span>QUẢN TRỊ</span></div></div></aside>
    <div className="main-shell"><header className="topbar"><div className="breadcrumb"><button className="icon-btn mobile-only" aria-label="Mở menu" onClick={() => setMobileMenu(true)}><Menu size={20}/></button><span>Quản trị</span><ChevronRight size={14}/><strong>{NAV.find(n => n.id === tab)?.label}</strong></div><div className="topbar-right"><span className="live-badge"><span className="status-dot"/> Đã xác thực</span><div className="topbar-divider"/><span className="admin-avatar"><ShieldCheck size={17}/></span><div className="admin-role"><strong>Quản trị viên</strong><span>Quyền vận hành</span></div></div></header>
      <main className="main-content"><div className="page-heading"><div><div className="eyebrow">TRUNG TÂM QUẢN TRỊ</div><h1>{NAV.find(n => n.id === tab)?.label}</h1><p>{{ overview: 'Nắm bắt thế giới của bạn, từ những điều quan trọng nhất.', players: 'Chăm sóc người chơi và quản lý tiến trình nhân vật.', items: 'Tra cứu danh mục và cấp vật phẩm trực tiếp cho người chơi.', giftcodes: 'Tạo những phần quà ý nghĩa cho cộng đồng của bạn.', world: 'Theo dõi bản đồ, tông môn và các giao dịch trong thế giới.', reports: 'Lắng nghe cộng đồng và xử lý báo cáo vi phạm.', config: 'Điều chỉnh thông số vận hành và trải nghiệm khởi đầu.', history: 'Theo dấu những thay đổi trong không gian quản trị.' }[tab]}</p></div><div className="heading-actions">{tab === 'players' && <button className="btn" disabled={!filteredPlayers.length} onClick={() => downloadCsv('nguoi-choi', [['ID', 'Tài khoản', 'Nhân vật', 'Cảnh giới', 'Bản đồ', 'Trực tuyến', 'Khóa'], ...filteredPlayers.map(p => [playerId(p), p.username, p.name, p.realm, p.map, p.online ? 'Có' : 'Không', p.banned ? 'Có' : 'Không'])])}><ArrowDownToLine size={16}/> Xuất CSV</button>}{tab === 'history' && <button className="btn" disabled={!filteredHistory.length} onClick={() => downloadCsv('nhat-ky', [['Thời gian', 'Thao tác', 'Đối tượng', 'Lý do'], ...filteredHistory.map(h => [when(h.at), h.action, h.target, h.reason])])}><ArrowDownToLine size={16}/> Xuất CSV</button>}<button className="btn" disabled={loading || busy} onClick={() => { if (tab !== 'config' || !config || JSON.stringify(config) === configOriginal || window.confirm('Tải lại sẽ bỏ cấu hình chưa lưu. Tiếp tục?'))
        void refresh(); }}><RefreshCw size={16} className={loading ? 'spin' : ''}/> Làm mới</button>{tab === 'giftcodes' && <button className="btn primary" onClick={() => {setEditingGiftCode(null);setGiftEditor({ code: '', stones: 500, exp: 0, items: {}, active: true, expiresAt: 0 });}}><Gift size={16}/> Tạo giftcode</button>}</div></div>
      <div className="data-toolbar"><span><span className={`status-dot ${error ? 'warning' : ''}`}/>{updated ? `Cập nhật lúc ${updated.toLocaleTimeString('vi-VN')}` : 'Đang kết nối máy chủ…'}</span><label className="refresh-toggle"><input type="checkbox" checked={autoRefresh} onChange={e => setAutoRefresh(e.target.checked)}/> Tự làm mới 30 giây{tab === 'config' && <span> · tạm dừng khi chỉnh sửa</span>}</label></div>
      {error && <div className="error-banner" role="alert"><CircleHelp size={19}/><span>{error}</span><button aria-label="Đóng thông báo lỗi" onClick={() => setError('')}><X size={16}/></button></div>}
      {loading && <div className="loading-bar" aria-label="Đang tải dữ liệu"/>}

      {tab === 'overview' && <>
        <section className="overview-hero"><div><div className="section-tag"><span className="status-dot"/> GÓC NHÌN ĐIỀU HÀNH</div><h2>Quản trị Tu Tiên Pixel</h2><p>Mọi dữ liệu bên dưới được lấy trực tiếp từ máy chủ của bạn.</p><button className="hero-link" onClick={() => navigate('players')}>Đến quản lý người chơi <ArrowUpRight size={17}/></button></div><div className="hero-emblem" aria-hidden="true"><GameSeal/><span>TU TIÊN PIXEL</span></div></section>
        <div className="stat-grid">{[{ label: 'Tổng tài khoản', value: overview.accounts, icon: Users, note: 'Tài khoản đã đăng ký', tone: 'green' }, { label: 'Đang trực tuyến', value: overview.online, icon: Wifi, note: 'Kết nối đang hoạt động', tone: 'blue' }, { label: 'Nhân vật', value: overview.characters, icon: Swords, note: 'Đã tạo trong thế giới', tone: 'gold' }, { label: 'Tông môn', value: typeof overview.sects === 'number' ? overview.sects : arr(overview.sects).length, icon: ShieldCheck, note: 'Cộng đồng được thành lập', tone: 'purple' }].map(card => <section className="stat-card" key={card.label}><div className="stat-top"><span>{card.label}</span><span className={`stat-icon ${card.tone}`}><card.icon size={19}/></span></div><strong>{overview.accounts === undefined ? '—' : num(card.value)}</strong><small><span className="tiny-dot"/> {card.note}</small></section>)}</div>
        <div className="overview-grid"><section className="panel"><header className="panel-heading"><div><h2>Hoạt động quản trị</h2><p>Những thay đổi mới nhất trên máy chủ</p></div><button className="text-link" onClick={() => navigate('history')}>Xem tất cả <ArrowRight size={15}/></button></header>{recent.length ? <div className="timeline">{recent.map((h, i) => <div className="timeline-row" key={h.id || i}><span className="timeline-icon"><History size={16}/></span><div><strong>{h.action}</strong><p>{h.reason || h.target || 'Thao tác quản trị'}</p></div><time>{when(h.at)}</time></div>)}</div> : <Empty text="Chưa có thao tác quản trị" detail="Nhật ký sẽ tự cập nhật khi bạn thực hiện thay đổi."/>}</section><section className="panel quick-panel"><header className="panel-heading"><div><h2>Truy cập nhanh</h2><p>Các công cụ bạn thường cần</p></div><Sparkles size={18}/></header>{[{ id: 'players' as Tab, title: 'Hỗ trợ người chơi', sub: 'Tra cứu, cấp tài nguyên, kiểm duyệt', icon: Users }, { id: 'giftcodes' as Tab, title: 'Quà tặng cộng đồng', sub: 'Tạo và quản lý mã nhận thưởng', icon: Gift }, { id: 'config' as Tab, title: 'Điều chỉnh thế giới', sub: 'Tỷ lệ thưởng và cấu hình tân thủ', icon: Settings2 }].map(v => <button className="quick-action" key={v.id} onClick={() => navigate(v.id)}><span><v.icon size={20}/></span><div><strong>{v.title}</strong><small>{v.sub}</small></div><ChevronRight size={17}/></button>)}<div className="quick-foot"><CheckCircle2 size={15}/> Kết nối trực tiếp · Không dùng dữ liệu mẫu</div></section></div>
        <section className="panel"><header className="panel-heading"><div><h2>Người chơi trong thế giới</h2><p>Danh sách nhân vật hiện có trên máy chủ</p></div><button className="text-link" onClick={() => navigate('players')}>Quản lý người chơi <ArrowRight size={15}/></button></header>{players.length ? <div className="table-scroll"><table><thead><tr><th>Người chơi</th><th>Cảnh giới</th><th>Bản đồ</th><th>Trạng thái</th><th /></tr></thead><tbody>{players.slice(0, 5).map(p => <tr key={playerId(p)}><td><div className="person-cell"><span className="person-avatar">{(p.name || p.username || 'P').slice(0, 1).toUpperCase()}</span><div><strong>{p.name || 'Chưa tạo nhân vật'}</strong><small>{p.username}</small></div></div></td><td>{findName(realms, p.realm)}</td><td>{findName(maps, p.map || p.mapId)}</td><td><Badge tone={p.online ? 'green' : ''}><span className="tiny-dot"/>{p.online ? 'Trực tuyến' : 'Ngoại tuyến'}</Badge></td><td><button className="icon-btn" aria-label={`Quản lý ${p.name || p.username}`} disabled={busy} onClick={() => void openPlayer(p)}><ArrowUpRight size={17}/></button></td></tr>)}</tbody></table></div> : <Empty text="Thế giới đang chờ đạo hữu" detail="Nhân vật mới sẽ xuất hiện tại đây sau khi được tạo trong game."/>}</section>
      </>}

      {tab === 'players' && <section className="panel"><header className="panel-heading"><div><h2>Tất cả người chơi <span className="count-pill">{num(players.length)}</span></h2><p>Tra cứu theo tên nhân vật, tài khoản hoặc ID</p></div></header><div className="filters"><div className="search-box"><Search size={17}/><input aria-label="Tìm người chơi" placeholder="Tìm tên, tài khoản, ID…" value={query} onChange={e => setQuery(e.target.value)}/></div><select aria-label="Lọc trạng thái người chơi" value={filter} onChange={e => setFilter(e.target.value)}><option value="all">Tất cả trạng thái</option><option value="online">Đang trực tuyến</option><option value="offline">Ngoại tuyến</option><option value="banned">Đang bị khóa</option></select></div>{filteredPlayers.length ? <div className="table-scroll"><table><thead><tr><th>Người chơi</th><th>Cảnh giới</th><th>Linh thạch</th><th>Bản đồ</th><th>Trạng thái</th><th /></tr></thead><tbody>{rows(filteredPlayers).map(p => <tr key={playerId(p)}><td><div className="person-cell"><span className="person-avatar">{(p.name || p.username || 'P').slice(0, 1).toUpperCase()}</span><div><strong>{p.name || 'Chưa tạo nhân vật'}</strong><small>{p.username}</small></div></div></td><td>{findName(realms, p.realm)}</td><td><span className="coin-value"><Coins size={13}/> {num(p.stones)}</span></td><td>{findName(maps, p.map || p.mapId)}</td><td><Badge tone={p.banned ? 'red' : p.online ? 'green' : ''}>{p.banned ? 'Đã khóa' : p.online ? 'Trực tuyến' : 'Ngoại tuyến'}</Badge></td><td><button className="btn small" disabled={busy} onClick={() => void openPlayer(p)}>Quản lý <ArrowUpRight size={14}/></button></td></tr>)}</tbody></table></div> : <Empty text={query || filter !== 'all' ? 'Không tìm thấy người chơi' : 'Chưa có nhân vật'} detail={query || filter !== 'all' ? 'Thử đổi từ khóa hoặc bộ lọc.' : 'Danh sách sẽ cập nhật khi người chơi tạo nhân vật.'}/>}<Pager page={page} count={filteredPlayers.length} onChange={setPage}/></section>}

      {tab === 'items' && <section className="panel"><header className="panel-heading"><div><h2>Kho dữ liệu vật phẩm <span className="count-pill">{num(items.length)}</span></h2><p>Danh mục thực tế từ game · Giá hiển thị là giá bán NPC</p></div><Package size={23}/></header><div className="filters"><div className="search-box"><Search size={17}/><input aria-label="Tìm vật phẩm" placeholder="Tìm tên hoặc mã vật phẩm…" value={query} onChange={e => setQuery(e.target.value)}/></div><select aria-label="Lọc loại vật phẩm" value={filter} onChange={e => setFilter(e.target.value)}><option value="all">Tất cả loại</option>{[...new Set(items.map(i => i.kind || i.type || 'other'))].sort().map(kind => <option key={kind}>{kind}</option>)}</select></div><div className="info-strip"><CircleHelp size={16}/> Chọn người chơi trong mục Người chơi để cấp vật phẩm vào hành trang.</div>{filteredItems.length ? <div className="table-scroll"><table><thead><tr><th>Vật phẩm</th><th>Mã định danh</th><th>Loại</th><th>Giá bán NPC</th></tr></thead><tbody>{rows(filteredItems).map(i => <tr key={i.id}><td><div className="item-cell"><span className="item-icon"><Package size={18}/></span><strong>{i.name || i.id}</strong></div></td><td><code>{i.id}</code></td><td><Badge>{i.kind || i.type || '—'}</Badge></td><td>{i.sellPrice > 0 ? <span className="coin-value">{num(i.sellPrice)} LT</span> : 'Không bán NPC'}</td></tr>)}</tbody></table></div> : <Empty text="Không tìm thấy vật phẩm" detail="Thử thay đổi từ khóa hoặc loại vật phẩm."/>}<Pager page={page} count={filteredItems.length} onChange={setPage}/></section>}

      {tab === 'giftcodes' && <><div className="mini-stats"><span><Gift size={18}/> Tổng số mã <strong>{num(gifts.length)}</strong></span><span><CheckCircle2 size={18}/> Đang hoạt động <strong>{num(gifts.filter(g => g.active !== false && (!g.expiresAt || g.expiresAt > Date.now())).length)}</strong></span><span><Users size={18}/> Lượt đã nhận <strong>{num(gifts.reduce((n, g) => n + Number(g.usedCount || 0), 0))}</strong></span></div><section className="panel"><header className="panel-heading"><div><h2>Giftcode & phần thưởng</h2><p>Mỗi tài khoản nhận một lần cho mỗi mã</p></div></header><div className="filters"><div className="search-box"><Search size={17}/><input aria-label="Tìm giftcode" placeholder="Tìm mã quà tặng…" value={query} onChange={e => setQuery(e.target.value)}/></div><select aria-label="Lọc giftcode" value={filter} onChange={e => setFilter(e.target.value)}><option value="all">Tất cả mã</option><option value="active">Đang hoạt động</option><option value="inactive">Tắt / hết hạn</option></select></div>{filteredGifts.length ? <div className="table-scroll"><table><thead><tr><th>Mã quà tặng</th><th>Phần thưởng</th><th>Lượt nhận</th><th>Hạn sử dụng</th><th>Trạng thái</th><th /></tr></thead><tbody>{rows(filteredGifts).map(g => <tr key={g.code}><td><code className="gift-code">{g.code}</code></td><td><span className="coin-value">{num(g.stones)} LT</span><small className="table-sub">{num(g.exp)} EXP · {Object.keys(g.items || {}).length} loại vật phẩm</small></td><td>{num(g.usedCount)}</td><td>{g.expiresAt ? when(g.expiresAt) : 'Không giới hạn'}</td><td><Badge tone={g.active !== false && (!g.expiresAt || g.expiresAt > Date.now()) ? 'green' : ''}>{g.active !== false && (!g.expiresAt || g.expiresAt > Date.now()) ? 'Hoạt động' : 'Tắt / hết hạn'}</Badge></td><td><div className="row-actions"><button className="btn small" onClick={() => {setEditingGiftCode(g.code);setGiftEditor({ ...g, items: { ...(g.items || {}) } });}}>Chỉnh sửa</button><button className="icon-btn danger-text" aria-label={`Xóa mã ${g.code}`} onClick={() => ask({ title: `Xóa giftcode ${g.code}?`, description: 'Mã sẽ ngừng được sử dụng. Phần quà đã nhận không bị thu hồi.', endpoint: `giftcodes/${encodeURIComponent(g.code)}`, method: 'DELETE', danger: true })}><X size={16}/></button></div></td></tr>)}</tbody></table></div> : <Empty text="Chưa có giftcode phù hợp" detail="Tạo một mã mới hoặc thay đổi bộ lọc để xem kết quả."/>}<Pager page={page} count={filteredGifts.length} onChange={setPage}/></section></>}

      {tab === 'world' && <><section className="panel"><header className="panel-heading"><div><h2>Thông báo toàn máy chủ</h2><p>Gửi nội dung tới những người chơi đang kết nối</p></div><Megaphone size={21}/></header><form className="announcement-form" onSubmit={e => { e.preventDefault(); ask({title: 'Gửi thông báo toàn máy chủ?', description: announcement, endpoint: 'announcement', payload: {text: announcement.trim()}}); }}><label>Nội dung thông báo<textarea aria-label="Nội dung thông báo" maxLength={500} rows={3} required value={announcement} onChange={e => setAnnouncement(e.target.value)} placeholder="Nhập nội dung muốn gửi tới cộng đồng…"/></label><button className="btn primary" disabled={busy || !announcement.trim()}><Megaphone size={15}/> Gửi thông báo</button></form></section><div className="stat-grid three">{[{ name: 'Bản đồ', count: arr(world.maps).length, icon: Globe2 }, { name: 'Tông môn', count: arr(world.sects).length, icon: ShieldCheck }, { name: 'Tin rao chợ', count: arr(world.marketListings).filter(m => !m.sold && !m.claimed).length, icon: Coins }].map(v => <section className="stat-card" key={v.name}><div className="stat-top"><span>{v.name}</span><v.icon size={20}/></div><strong>{num(v.count)}</strong><small>Dữ liệu hiện tại trên máy chủ</small></section>)}</div><section className="panel"><header className="panel-heading"><div><h2>Bản đồ & người chơi</h2><p>Phân bố kết nối theo thế giới</p></div><Globe2 size={21}/></header><div className="world-grid">{arr(world.maps).map(m => <article className="world-card" key={m.id}><div className="world-card-icon"><Globe2 size={22}/></div><strong>{m.name || m.id}</strong><code>{m.id}</code><div><span className="status-dot"/><span>{num(m.online ?? m.players)} người trực tuyến</span></div></article>)}</div>{!arr(world.maps).length && <Empty text="Chưa có dữ liệu bản đồ"/>}</section><div className="overview-grid"><section className="panel"><header className="panel-heading"><div><h2>Tông môn</h2><p>Cộng đồng trong thế giới</p></div></header>{arr(world.sects).length ? <div className="table-scroll"><table><thead><tr><th>Tông môn</th><th>Thành viên</th><th>Cấp độ</th></tr></thead><tbody>{arr(world.sects).map((s, i) => <tr key={s.id || i}><td><strong>{s.name || s.ten || s.id}</strong></td><td>{num(Array.isArray(s.members) ? s.members.length : s.memberCount ?? s.members)}</td><td>{s.level ?? s.cap ?? '—'}</td></tr>)}</tbody></table></div> : <Empty text="Chưa có tông môn"/>}</section><section className="panel"><header className="panel-heading"><div><h2>Chợ giao dịch</h2><p>Các tin rao đang có trên máy chủ</p></div></header>{arr(world.marketListings).filter(m => !m.sold && !m.claimed).length ? <div className="table-scroll"><table><thead><tr><th>Vật phẩm</th><th>Số lượng</th><th>Giá</th></tr></thead><tbody>{arr(world.marketListings).filter(m => !m.sold && !m.claimed).slice(0, 30).map((m, i) => <tr key={m.id || i}><td>{findName(items, m.itemId ?? m.item_id ?? m.item)}</td><td>{num(m.qty ?? m.quantity)}</td><td className="coin-value">{num(m.price)} LT</td></tr>)}</tbody></table></div> : <Empty text="Chưa có tin rao"/>}{arr(world.marketListings).filter(m => !m.sold && !m.claimed).length > 30 && <p className="panel-foot">Hiển thị 30 / {num(arr(world.marketListings).filter(m => !m.sold && !m.claimed).length)} tin rao.</p>}</section></div></>}

      {tab === 'reports' && <ReportsPanel reports={reports} ask={ask} busy={busy}/>}
      {tab === 'config' && config && <form onSubmit={e => { e.preventDefault(); ask({ title: 'Lưu cấu hình máy chủ?', description: 'Các tỷ lệ được áp dụng cho hành động tiếp theo. Cổng và thông số tiến trình chỉ thay đổi sau khi khởi động lại server.', endpoint: 'server-config', payload: config }); }}><fieldset className="config-fieldset" disabled={loading || busy}><div className="info-strip"><CircleHelp size={17}/> Cấu hình tân thủ áp dụng cho nhân vật mới. Đổi cổng cần khởi động lại máy chủ. Nhịp mô phỏng cố định 10 Hz. Giới hạn người chơi/khu và số khu hiện chưa được runtime thực thi nên chỉ hiển thị, không cho chỉnh sửa.</div>{[{ id: 'rates', title: 'Tỷ lệ nhận thưởng', sub: 'Điều chỉnh tốc độ phát triển và tài nguyên', icon: Sparkles, fields: [['exp_kill_multiplier', 'Kinh nghiệm hạ quái', '×', 0, 1000, 0.1], ['exp_meditate_multiplier', 'Kinh nghiệm tu luyện', '×', 0, 1000, 0.1], ['stones_drop_multiplier', 'Linh thạch rơi', '×', 0, 1000, 0.1], ['item_drop_chance_multiplier', 'Hệ số rơi vật phẩm', '×', 0, 1000, 0.1]] }, { id: 'server', title: 'Thông số máy chủ', sub: 'Cổng kết nối; các thông số khu vực chỉ hiển thị vì chưa được runtime thực thi', icon: Settings2, fields: [['port', 'Cổng máy chủ', '', 1, 65535, 1], ['max_players_per_khu', 'Người chơi tối đa / khu', 'người', 1, 10000, 1], ['default_khu_count', 'Số khu mặc định', 'khu', 1, 100, 1]] }, { id: 'starter', title: 'Khởi đầu của tân thủ', sub: 'Phần thưởng và vị trí cho nhân vật mới', icon: Swords, fields: [['stones', 'Linh thạch khởi đầu', 'LT', 0, 1000000000, 1], ['exp', 'Kinh nghiệm khởi đầu', 'EXP', 0, 1000000000, 1], ['spawn_tx', 'Tọa độ ô X', '', 0, 10000, 1], ['spawn_ty', 'Tọa độ ô Y', '', 0, 10000, 1]] }].map(section => <section className="panel config-panel" key={section.id}><header className="panel-heading"><div className="config-section-title"><span className="stat-icon green"><section.icon size={21}/></span><div><h2>{section.title}</h2><p>{section.sub}</p></div></div></header><div className="form-grid">{section.fields.map(([field, label, unit, min, max, step]) => <label key={String(field)}>{String(label)}<div className="input-unit"><input aria-label={String(label)} type="number" required min={Number(min)} max={Number(max)} step={Number(step)} disabled={section.id === "server" && field !== "port"} value={config[section.id]?.[field] ?? ''} onChange={e => updateConfig(section.id, String(field), e.target.value)}/>{unit && <span>{String(unit)}</span>}</div></label>)}{section.id === 'starter' && <><label>Cảnh giới khởi đầu<select value={config.starter.realm} onChange={e => updateConfig('starter', 'realm', e.target.value)}>{realms.some(r => r.id === config.starter.realm) ? null : <option value={config.starter.realm}>{config.starter.realm}</option>}{realms.map(r => <option value={r.id} key={r.id}>{r.name || r.id}</option>)}</select></label><label>Bản đồ khởi đầu<select value={config.starter.map_id} onChange={e => updateConfig('starter', 'map_id', e.target.value)}>{maps.filter(m => m.teleportable !== false).map(m => <option value={m.id} key={m.id}>{m.name || m.id}</option>)}</select></label><StarterItemsEditor items={items} value={config.starter.items || {}} onChange={value => setConfig({...config, starter: {...config.starter, items: value}})}/></>}</div></section>)}<div className="save-bar"><div><ShieldCheck size={19}/><span>{JSON.stringify(config) !== configOriginal ? 'Bạn có thay đổi chưa lưu' : 'Cấu hình đã đồng bộ với máy chủ'}</span></div><button className="btn primary" disabled={busy || JSON.stringify(config) === configOriginal}><Check size={17}/> Lưu cấu hình</button></div></fieldset></form>}

      {tab === 'history' && <section className="panel"><header className="panel-heading"><div><h2>Nhật ký thao tác <span className="count-pill">{num(history.length)}</span></h2><p>Những thay đổi được ghi nhận bởi máy chủ</p></div><History size={22}/></header><div className="filters"><div className="search-box"><Search size={17}/><input aria-label="Tìm nhật ký" placeholder="Tìm thao tác, đối tượng, lý do…" value={query} onChange={e => setQuery(e.target.value)}/></div></div>{filteredHistory.length ? <div className="table-scroll"><table><thead><tr><th>Thời gian</th><th>Thao tác</th><th>Đối tượng</th><th>Lý do / chi tiết</th></tr></thead><tbody>{rows(filteredHistory).map((h, i) => <tr key={h.id || i}><td className="nowrap">{when(h.at)}</td><td><Badge tone="green">{h.action}</Badge></td><td><code>{h.target || 'Máy chủ'}</code></td><td><span>{h.reason || '—'}</span>{h.details && <details className="json-details"><summary>Chi tiết</summary><pre>{JSON.stringify(h.details, null, 2)}</pre></details>}</td></tr>)}</tbody></table></div> : <Empty text="Chưa có nhật ký phù hợp" detail="Các thao tác được ghi sau khi thực hiện thành công."/>}<Pager page={page} count={filteredHistory.length} onChange={setPage}/></section>}
      <footer className="main-footer"><span>TU TIÊN PIXEL <i>/</i> QUẢN TRỊ TIÊN GIỚI</span><span><ShieldCheck size={13}/> Dữ liệu trực tiếp từ máy chủ</span></footer>
      </main>
    </div>
    {toast && <div className="toast" role="status"><CheckCircle2 size={20}/><span>{toast}</span><button aria-label="Đóng thông báo" onClick={() => setToast('')}><X size={16}/></button></div>}

    {detail && player && !confirm && <Modal title={player.name || player.username || 'Chi tiết người chơi'} subtitle={`Tài khoản ${player.username} · ${playerId(player)}`} onClose={() => { if (!busy)
            setDetail(null); }}><div className="player-summary"><span className="person-avatar large">{(player.name || player.username || 'P').slice(0, 1).toUpperCase()}</span><div><strong>{findName(realms, save.realm || player.realm)}</strong><span>{findName(maps, player.map || player.mapId)} · <span className="coin-value">{num(save.stones)} LT</span> · {num(save.exp)} EXP</span></div><Badge tone={detail.banned ? 'red' : detail.online ? 'green' : ''}>{detail.banned ? 'Đã khóa' : detail.online ? 'Trực tuyến' : 'Ngoại tuyến'}</Badge></div>{detail.banReason && <div className="info-strip">Lý do khóa: {detail.banReason}</div>}<div className="subtabs"><button className={playerTab === 'actions' ? 'active' : ''} onClick={() => setPlayerTab('actions')}>Công cụ GM</button><button className={playerTab === 'inventory' ? 'active' : ''} onClick={() => setPlayerTab('inventory')}>Hành trang</button><button className={playerTab === 'data' ? 'active' : ''} onClick={() => setPlayerTab('data')}>Dữ liệu nhân vật</button></div>
      {playerTab === 'actions' && <div className="player-actions">{player.hasCharacter === false ? <div className="info-strip">Tài khoản chưa tạo nhân vật. Hiện chỉ có thể dùng công cụ kiểm duyệt bên dưới.</div> : <><section><div className="action-mode"><h3><Coins size={17}/> Điều chỉnh tài nguyên</h3><select aria-label="Chế độ tài nguyên" value={grant.currencyMode} onChange={e => setGrant({...grant, currencyMode:e.target.value})}><option value="grant">Cộng thêm</option><option value="revoke">Thu hồi</option><option value="setCurrency">Đặt số dư</option></select></div><form className="action-form" onSubmit={e => { e.preventDefault(); ask({ title: grant.currencyMode === 'setCurrency' ? 'Đặt số dư tài nguyên?' : grant.currencyMode === 'revoke' ? 'Thu hồi tài nguyên?' : 'Cấp tài nguyên cho người chơi?', description: `${grant.currencyMode === "setCurrency" ? "Đặt số dư" : grant.currencyMode === "revoke" ? "Thu hồi" : "Cộng"} ${num(grant.amount)} ${currencies[grant.currency]} cho ${player.name || player.username}.`, endpoint, payload: { action: grant.currencyMode === 'setCurrency' ? 'setCurrency' : 'grant', currency: grant.currency, amount: grant.currencyMode === 'revoke' ? -grant.amount : grant.amount }, danger: grant.currencyMode !== 'grant' }); }}><label>Loại tài nguyên<select value={grant.currency} onChange={e => setGrant({ ...grant, currency: e.target.value })}><option value="stones">Linh thạch</option><option value="exp">Kinh nghiệm</option></select></label><label>Số lượng<input type="number" min={grant.currencyMode === "setCurrency" ? 0 : 1} max="1000000000" required value={grant.amount} onChange={e => setGrant({ ...grant, amount: Number(e.target.value) })}/></label><button className="btn primary" disabled={busy}>{grant.currencyMode === "setCurrency" ? "Đặt số dư" : grant.currencyMode === "revoke" ? "Thu hồi tài nguyên" : "Cấp tài nguyên"}</button></form></section><section><div className="action-mode"><h3><Package size={17}/> Điều chỉnh vật phẩm</h3><select aria-label="Chế độ vật phẩm" value={grant.itemMode} onChange={e => setGrant({...grant, itemMode:e.target.value})}><option value="grant">Cấp vật phẩm</option><option value="revoke">Thu hồi</option></select></div><form className="action-form" onSubmit={e => { e.preventDefault(); ask({ title: grant.itemMode === 'revoke' ? 'Thu hồi vật phẩm?' : 'Cấp vật phẩm cho người chơi?', description: `${findName(items, grant.itemId)} × ${num(grant.qty)} ${grant.itemMode === "revoke" ? "sẽ được thu hồi khỏi" : "sẽ được thêm vào"} hành trang.`, endpoint, payload: { action: 'item', itemId: grant.itemId, qty: grant.itemMode === 'revoke' ? -grant.qty : grant.qty }, danger: grant.itemMode === 'revoke' }); }}><label>Vật phẩm<select required value={grant.itemId} onChange={e => setGrant({ ...grant, itemId: e.target.value })}><option value="">Chọn vật phẩm…</option>{items.map(i => <option value={i.id} key={i.id}>{i.name || i.id} · {i.id}</option>)}</select></label><label>Số lượng<input type="number" min="1" max="1000000" required value={grant.qty} onChange={e => setGrant({ ...grant, qty: Number(e.target.value) })}/></label><button className="btn primary" disabled={busy}>{grant.itemMode === "revoke" ? "Thu hồi vật phẩm" : "Cấp vật phẩm"}</button></form></section><section><h3><Globe2 size={17}/> Dịch chuyển</h3><form className="action-form two-fields" onSubmit={e => { e.preventDefault(); ask({ title: 'Dịch chuyển người chơi?', description: `Chuyển ${player.name || player.username} tới ${findName(maps, grant.mapId)}.`, endpoint, payload: { action: 'teleport', mapId: grant.mapId } }); }}><label>Bản đồ đích<select value={grant.mapId} required onChange={e => setGrant({ ...grant, mapId: e.target.value })}><option value="">Chọn bản đồ…</option>{maps.map(m => <option value={m.id} key={m.id} disabled={m.teleportable === false}>{m.name || m.id}{m.teleportable === false ? " · bản đồ sự kiện" : ""}</option>)}</select></label><button className="btn" disabled={busy}>Dịch chuyển</button></form></section><section><h3><Swords size={17}/> Cảnh giới & hồi phục</h3><form className="action-form two-fields" onSubmit={e => { e.preventDefault(); ask({ title: 'Thay đổi cảnh giới?', description: `Đặt cảnh giới ${findName(realms, grant.realm)} cho người chơi.`, endpoint, payload: { action: 'realm', realm: grant.realm } }); }}><label>Cảnh giới<select value={grant.realm} required onChange={e => setGrant({ ...grant, realm: e.target.value })}><option value="">Chọn cảnh giới…</option>{realms.map(r => <option value={r.id} key={r.id}>{r.name || r.id}</option>)}</select></label><button className="btn" disabled={busy}>Đặt cảnh giới</button></form><button className="btn small" disabled={busy} onClick={() => ask({ title: 'Hồi phục nhân vật?', description: 'Khôi phục sinh lực và tài nguyên chiến đấu của người chơi.', endpoint, payload: { action: 'heal' } })}><Activity size={15}/> Hồi phục nhân vật</button></section></>}<section className="moderation"><h3><ShieldOff size={17}/> Kiểm duyệt tài khoản</h3><p>Những thao tác này có thể gián đoạn phiên chơi hiện tại.</p><div className="row-actions"><button className="btn" disabled={busy || !detail.online} onClick={() => ask({ title: 'Ngắt kết nối người chơi?', description: 'Người chơi sẽ bị ngắt khỏi phiên hiện tại và có thể đăng nhập lại.', endpoint: `${endpoint}/moderation`, payload: { action: 'kick' }, danger: true })}>Ngắt kết nối</button><button className="btn" disabled={busy} onClick={() => ask({ title: 'Cấm chat người chơi?', description: 'Người chơi sẽ không thể gửi tin nhắn trong thời gian cấm.', endpoint: `${endpoint}/moderation`, payload: { action: 'mute', durationMinutes: 60 }, danger: true })}>Cấm chat 60 phút</button><button className="btn" disabled={busy} onClick={() => ask({ title: 'Gỡ cấm chat?', description: 'Cho phép người chơi gửi tin nhắn trở lại.', endpoint: `${endpoint}/moderation`, payload: { action: 'unmute' } })}>Gỡ cấm chat</button><button className={`btn ${detail.banned ? '' : 'danger'}`} disabled={busy} onClick={() => ask({ title: detail.banned ? 'Mở khóa tài khoản?' : 'Khóa tài khoản người chơi?', description: detail.banned ? 'Người chơi có thể đăng nhập trở lại.' : 'Tài khoản sẽ bị chặn đăng nhập cho tới khi được mở khóa.', endpoint: `${endpoint}/moderation`, payload: { action: detail.banned ? 'unban' : 'ban' }, danger: !detail.banned })}>{detail.banned ? 'Mở khóa tài khoản' : 'Khóa tài khoản'}</button></div></section></div>}
      {playerTab === 'inventory' && (Object.keys(save.bag || {}).length ? <div className="inventory-list">{Object.entries(save.bag).map(([id, qty]) => <div key={id}><span className="item-icon"><Package size={17}/></span><div><strong>{findName(items, id)}</strong><code>{id}</code></div><Badge>× {num(qty)}</Badge></div>)}</div> : <Empty text="Hành trang trống"/>)}{playerTab === 'data' && <div className="data-preview"><div className="info-strip"><LockKeyhole size={16}/> Chỉ xem dữ liệu. Dùng công cụ GM để thay đổi có kiểm soát.</div><pre>{JSON.stringify(save, null, 2)}</pre></div>}</Modal>}

    {giftEditor && !confirm && <Modal title={editingGiftCode ? 'Chỉnh sửa giftcode' : 'Tạo giftcode mới'} subtitle="Thiết lập mã và phần thưởng cho người chơi." onClose={() => setGiftEditor(null)}><form className="gift-form" onSubmit={e => { e.preventDefault(); ask({ title: 'Lưu giftcode?', description: `Mã ${giftEditor.code.toUpperCase()} sẽ nhận các phần thưởng đã thiết lập.`, endpoint: 'giftcodes', payload: { ...giftEditor, code: giftEditor.code.toUpperCase() } }); }}><div className="form-grid"><label>Mã quà tặng<input required pattern="[A-Za-z0-9_-]{3,40}" maxLength={40} placeholder="VD: TANTHU2026" value={giftEditor.code} onChange={e => setGiftEditor({ ...giftEditor, code: e.target.value.toUpperCase() })} disabled={!!editingGiftCode}/><small>3–40 ký tự: chữ, số, dấu gạch ngang hoặc gạch dưới.</small>{!editingGiftCode && gifts.some(g => g.code === giftEditor.code) && <small className="danger-text">Mã đã tồn tại. Chọn Chỉnh sửa tại danh sách để cập nhật.</small>}</label><label>Hạn sử dụng<input type="datetime-local" value={giftEditor.expiresAt ? new Date(giftEditor.expiresAt - new Date(giftEditor.expiresAt).getTimezoneOffset() * 60000).toISOString().slice(0, 16) : ''} onChange={e => setGiftEditor({ ...giftEditor, expiresAt: e.target.value ? new Date(e.target.value).getTime() : 0 })}/><small>Để trống nếu không giới hạn thời gian.</small></label><label>Linh thạch<input type="number" min="0" max="1000000000" required value={giftEditor.stones} onChange={e => setGiftEditor({ ...giftEditor, stones: Number(e.target.value) })}/></label><label>Kinh nghiệm<input type="number" min="0" max="1000000000" required value={giftEditor.exp} onChange={e => setGiftEditor({ ...giftEditor, exp: Number(e.target.value) })}/></label></div><label className="checkbox-label"><input type="checkbox" checked={giftEditor.active !== false} onChange={e => setGiftEditor({ ...giftEditor, active: e.target.checked })}/> Kích hoạt mã quà tặng</label><div className="gift-item-editor"><h3>Vật phẩm đi kèm</h3><div className="action-form"><label>Vật phẩm<select value={giftItem} onChange={e => setGiftItem(e.target.value)}><option value="">Chọn vật phẩm…</option>{items.map(i => <option key={i.id} value={i.id}>{i.name || i.id}</option>)}</select></label><label>Số lượng<input type="number" min="1" max="1000000" value={giftQty} onChange={e => setGiftQty(Number(e.target.value))}/></label><button className="btn" type="button" disabled={!giftItem || !Number.isInteger(giftQty) || giftQty < 1 || giftQty > 1000000} onClick={() => { setGiftEditor({ ...giftEditor, items: { ...giftEditor.items, [giftItem]: giftQty } }); setGiftItem(''); }}>Thêm</button></div><div className="reward-chips">{Object.entries(giftEditor.items || {}).map(([id, qty]) => <span key={id}>{findName(items, id)} × {num(qty)}<button type="button" aria-label={`Bỏ ${id}`} onClick={() => { const next = { ...giftEditor.items }; delete next[id]; setGiftEditor({ ...giftEditor, items: next }); }}><X size={13}/></button></span>)}</div></div><div className="modal-footer"><button className="btn" type="button" onClick={() => setGiftEditor(null)}>Hủy</button><button className="btn primary" disabled={busy || (!editingGiftCode && gifts.some(g => g.code === giftEditor.code))}><Check size={16}/> Lưu giftcode</button></div></form></Modal>}

    {confirm && <Modal title={confirm.title} onClose={() => { if (!busy)
        setConfirm(null); }}><form className="confirm-form" onSubmit={execute}><div className={`confirm-symbol ${confirm.danger ? 'danger-tone' : ''}`}>{confirm.danger ? <ShieldOff size={27}/> : <ShieldCheck size={27}/>}</div><p>{confirm.description}</p>{confirm.payload && <label>Lý do / ghi chú<textarea placeholder="Mô tả lý do để lưu vào nhật ký…" required={confirm.danger} maxLength={500} rows={3} value={reason} onChange={e => setReason(e.target.value)}/></label>}{error && <div className="inline-error" role="alert">{error}</div>}<div className="modal-footer"><button className="btn" type="button" disabled={busy} onClick={() => setConfirm(null)}>Quay lại</button><button className={`btn ${confirm.danger ? 'danger' : 'primary'}`} disabled={busy}>{busy ? <Loader2 size={16} className="spin"/> : <Check size={16}/>} {busy ? 'Đang xử lý…' : 'Xác nhận'}</button></div></form></Modal>}
  </div>;
}
