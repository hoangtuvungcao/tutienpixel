import { AuthSession, AuthUser } from '../types/gameTypes';

type AuthStateListener = (event: string, session: AuthSession | null) => void;

interface ApiResult<T = Record<string, unknown>> {
  ok: boolean;
  status: number;
  data: T;
}

// Share auth intent revisions across clients and repeated initialization.
// A response started before sign-out/account switching must not restore or
// invalidate the session selected by the newer operation.
const authRevisions = new Map<string, number>();

export function initializeSupabaseAuthClient(): void {
  function createSupabaseCompatibleClient(
    supabaseUrl: string,
    supabaseKey: string,
    options?: { auth?: { storageKey?: string } }
  ) {
    const baseUrl = String(supabaseUrl || window.location.origin).replace(/\/+$/, '');
    const storageKey = options?.auth?.storageKey || 'pntt_session_v1';
    const authListeners: AuthStateListener[] = [];

    function authRevision(): number {
      return authRevisions.get(storageKey) || 0;
    }

    function beginAuthChange(): number {
      const revision = authRevision() + 1;
      authRevisions.set(storageKey, revision);
      return revision;
    }

    function validationIsCurrent(session: AuthSession, revision: number): boolean {
      return authRevision() === revision && loadStoredSession()?.access_token === session.access_token;
    }

    function supersededAuthResult() {
      return {
        data: { user: null, session: null },
        error: { message: 'Yêu cầu đăng nhập đã được thay thế bởi thao tác mới hơn.' }
      };
    }

    function loadStoredSession(): AuthSession | null {
      try {
        const raw = window.localStorage.getItem(storageKey);
        if (!raw) return null;
        const parsed = JSON.parse(raw);
        if (parsed && parsed.access_token && parsed.user) {
          return parsed as AuthSession;
        }
        if (parsed?.currentSession?.access_token) {
          return parsed.currentSession as AuthSession;
        }
        return null;
      } catch {
        return null;
      }
    }

    function saveStoredSession(session: AuthSession | null): void {
      try {
        if (session) {
          window.localStorage.setItem(storageKey, JSON.stringify(session));
        } else {
          window.localStorage.removeItem(storageKey);
        }
      } catch {
        // Ignore storage errors in private mode
      }
    }

    function notifyAuthListeners(event: string, session: AuthSession | null): void {
      for (const listener of authListeners) {
        try {
          listener(event, session);
        } catch (err) {
          console.error('[SupabaseAuthClient] Listener error:', err);
        }
      }
    }

    async function requestApi<T = Record<string, unknown>>(
      path: string,
      method = 'GET',
      body?: unknown,
      accessToken?: string
    ): Promise<ApiResult<T>> {
      const headers: Record<string, string> = {
        'Content-Type': 'application/json',
        Accept: 'application/json',
        apikey: supabaseKey || ''
      };
      if (accessToken) {
        headers.Authorization = `Bearer ${accessToken}`;
      }
      const response = await fetch(`${baseUrl}${path}`, {
        method,
        headers,
        body: body !== undefined ? JSON.stringify(body) : undefined
      });
      const data = (await response.json().catch(() => ({}))) as T;
      return { ok: response.ok, status: response.status, data };
    }

    const auth = {
      onAuthStateChange(callback: AuthStateListener) {
        if (typeof callback === 'function') {
          authListeners.push(callback);
        }
        return {
          data: {
            subscription: {
              unsubscribe() {
                const index = authListeners.indexOf(callback);
                if (index >= 0) authListeners.splice(index, 1);
              }
            }
          }
        };
      },

      async getSession() {
        const session = loadStoredSession();
        const revision = authRevision();
        if (!session) {
          return { data: { session: null }, error: null };
        }
        try {
          const result = await requestApi<AuthUser>('/auth/v1/user', 'GET', undefined, session.access_token);
          if (!validationIsCurrent(session, revision)) {
            return { data: { session: loadStoredSession() }, error: null };
          }
          if (result.ok && result.data?.id) {
            session.user = result.data;
            saveStoredSession(session);
          } else if (result.status === 401 || result.status === 403) {
            saveStoredSession(null);
            notifyAuthListeners('SIGNED_OUT', null);
            return { data: { session: null }, error: { message: 'Phiên đăng nhập đã hết hạn.' } };
          }
          return { data: { session }, error: null };
        } catch {
          return { data: { session: validationIsCurrent(session, revision) ? session : loadStoredSession() }, error: null };
        }
      },

      async refreshSession() {
        const session = loadStoredSession();
        const revision = authRevision();
        if (!session) {
          return { data: { session: null, user: null }, error: { message: 'No session' } };
        }
        try {
          const result = await requestApi<AuthUser>('/auth/v1/user', 'GET', undefined, session.access_token);
          if (!validationIsCurrent(session, revision)) {
            const current = loadStoredSession();
            return { data: { session: current, user: current?.user || null }, error: null };
          }
          if (result.ok && result.data?.id) {
            session.user = result.data;
            saveStoredSession(session);
            notifyAuthListeners('TOKEN_REFRESHED', session);
          } else if (result.status === 401 || result.status === 403) {
            saveStoredSession(null);
            notifyAuthListeners('SIGNED_OUT', null);
            return { data: { session: null, user: null }, error: { message: 'Phiên đăng nhập đã hết hạn.' } };
          }
          const current = validationIsCurrent(session, revision) ? session : loadStoredSession();
          return { data: { session: current, user: current?.user || null }, error: null };
        } catch {
          const current = validationIsCurrent(session, revision) ? session : loadStoredSession();
          return { data: { session: current, user: current?.user || null }, error: null };
        }
      },

      async signUp(params: { email?: string; password?: string; options?: { data?: Record<string, unknown> } }) {
        const revision = beginAuthChange();
        const email = params?.email || '';
        const password = params?.password || '';
        const metadata = params?.options?.data || {};
        try {
          const result = await requestApi<Record<string, any>>('/auth/v1/signup', 'POST', {
            email,
            password,
            data: metadata
          });
          if (authRevision() !== revision) return supersededAuthResult();
          if (!result.ok || result.data.error) {
            return {
              data: { user: null, session: null },
              error: {
                message:
                  result.data?.error_description ||
                  result.data?.msg ||
                  result.data?.error ||
                  'Không tạo được tài khoản.'
              }
            };
          }
          const session: AuthSession = result.data.session || {
            access_token: result.data.access_token,
            token_type: 'bearer',
            expires_in: 31536000,
            refresh_token: result.data.refresh_token || result.data.access_token,
            user: result.data.user
          };
          saveStoredSession(session);
          notifyAuthListeners('SIGNED_IN', session);
          return { data: { user: session.user, session }, error: null };
        } catch (err: any) {
          if (authRevision() !== revision) return supersededAuthResult();
          return {
            data: { user: null, session: null },
            error: { message: err?.message || 'Failed to fetch' }
          };
        }
      },

      async signInWithPassword(params: { email?: string; password?: string }) {
        const revision = beginAuthChange();
        const email = params?.email || '';
        const password = params?.password || '';
        try {
          const result = await requestApi<Record<string, any>>(
            '/auth/v1/token?grant_type=password',
            'POST',
            { email, password }
          );
          if (authRevision() !== revision) return supersededAuthResult();
          if (!result.ok || result.data.error) {
            return {
              data: { user: null, session: null },
              error: {
                message:
                  result.data?.error_description ||
                  result.data?.msg ||
                  result.data?.error ||
                  'Invalid login credentials'
              }
            };
          }
          const session: AuthSession = result.data.session || {
            access_token: result.data.access_token,
            token_type: 'bearer',
            expires_in: 31536000,
            refresh_token: result.data.refresh_token || result.data.access_token,
            user: result.data.user
          };
          saveStoredSession(session);
          notifyAuthListeners('SIGNED_IN', session);
          return { data: { user: session.user, session }, error: null };
        } catch (err: any) {
          if (authRevision() !== revision) return supersededAuthResult();
          return {
            data: { user: null, session: null },
            error: { message: err?.message || 'Failed to fetch' }
          };
        }
      },

      async signOut() {
        beginAuthChange();
        saveStoredSession(null);
        notifyAuthListeners('SIGNED_OUT', null);
        return { error: null };
      }
    };

    function fromTable(tableName: string) {
      let filterUserId: string | null = null;
      const queryBuilder = {
        select() {
          return queryBuilder;
        },
        eq(column: string, value: string) {
          if (column === 'user_id') filterUserId = value;
          return queryBuilder;
        },
        async maybeSingle() {
          const session = loadStoredSession();
          const query = filterUserId ? `?user_id=${encodeURIComponent(filterUserId)}` : '';
          try {
            const result = await requestApi<Record<string, any>>(
              `/rest/v1/${tableName}${query}`,
              'GET',
              undefined,
              session?.access_token
            );
            if (!result.ok) {
              return { data: null, error: { message: 'Failed to load record' } };
            }
            const record = result.data?.data !== undefined ? result.data.data : result.data;
            return { data: record, error: null };
          } catch (err) {
            return { data: null, error: err };
          }
        },
        async upsert(payload: Record<string, unknown>) {
          const session = loadStoredSession();
          try {
            const result = await requestApi<Record<string, any>>(
              `/rest/v1/${tableName}`,
              'POST',
              payload,
              session?.access_token
            );
            if (!result.ok) {
              return { data: null, error: { message: 'Failed to save record' } };
            }
            return { data: result.data, error: null };
          } catch (err) {
            return { data: null, error: err };
          }
        }
      };
      return queryBuilder;
    }

    return {
      auth,
      from: fromTable
    };
  }

  window.supabase = {
    createClient: createSupabaseCompatibleClient
  };
}
