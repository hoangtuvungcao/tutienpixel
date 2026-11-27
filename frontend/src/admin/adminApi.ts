export class AdminApiError extends Error {
  constructor(message: string, public status = 0) { super(message); }
}

// Secrets belong to the current page's memory, never browser storage or URLs.
export function createAdminApi(getToken: () => string, onUnauthorized: () => void) {
  return async function request(endpoint: string, payload?: unknown, method?: string): Promise<any> {
    if (!/^[a-z][a-z0-9/_-]*(?:\?[^#]*)?$/i.test(endpoint) || endpoint.includes('..')) {
      throw new AdminApiError('Đường dẫn quản trị không hợp lệ.');
    }
    const token = getToken();
    if (!token) throw new AdminApiError('Vui lòng xác thực quản trị.', 401);
    const response = await fetch(`/api/admin/${endpoint}`, {
      method: method || (payload === undefined ? 'GET' : 'POST'),
      credentials: 'omit', cache: 'no-store', redirect: 'error',
      headers: { Accept: 'application/json', Authorization: `Bearer ${token}`,
        ...(payload !== undefined ? { 'Content-Type': 'application/json' } : {}) },
      body: payload === undefined ? undefined : JSON.stringify(payload),
      signal: AbortSignal.timeout(20000),
    });
    if (getToken() !== token) throw new DOMException('Phiên đã thay đổi.', 'AbortError');
    const data = await response.json().catch(() => null);
    if (getToken() !== token) throw new DOMException('Phiên đã thay đổi.', 'AbortError');
    if (response.status === 401 || response.status === 403) onUnauthorized();
    if (!response.ok || data?.ok === false || data?.error) {
      throw new AdminApiError(data?.error || data?.message || `Yêu cầu thất bại (HTTP ${response.status}).`, response.status);
    }
    if (data === null) throw new AdminApiError('Máy chủ trả về dữ liệu không hợp lệ.');
    return data;
  };
}

export function csvContent(rows: unknown[][]): string {
  return '\uFEFF' + rows.map(row => row.map(value => {
    let text = String(value ?? '');
    // Prevent spreadsheet formula execution when exporting player supplied names.
    if (/^[\s]*[=+@-]/.test(text)) text = "'" + text;
    return `"${text.replace(/"/g, '""')}"`;
  }).join(',')).join('\r\n');
}

export function downloadCsv(name: string, rows: unknown[][]) {
  const url = URL.createObjectURL(new Blob([csvContent(rows)], { type: 'text/csv;charset=utf-8' }));
  const link = document.createElement('a');
  link.href = url;
  link.download = `${name.replace(/[^a-z0-9_-]/gi, '-')}-${new Date().toISOString().slice(0, 10)}.csv`;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
