export interface RuntimeConfig {
  supabaseUrl: string;
  supabaseAnonKey: string;
  serverUrl: string;
  serverUrlTrongNuoc: string;
  saveIntervalSec: number;
  netTickHz: number;
  eventBudgetHz: number;
  turnstileSiteKey: string;
  environment: 'local' | 'production';
}

export interface AuthUserMetadata {
  username?: string;
  guest?: boolean;
}

export interface AuthUser {
  id: string;
  email: string;
  user_metadata: AuthUserMetadata;
  app_metadata?: {
    provider?: string;
    lien_ket_email?: string;
  };
}

export interface AuthSession {
  access_token: string;
  token_type: string;
  expires_in: number;
  refresh_token: string;
  user: AuthUser;
}

export interface TuTienEngineNamespace {
  bootEngine?: () => void;
  CONFIG?: Record<string, unknown>;
  Game?: {
    start: () => void;
    running: boolean;
  };
  Gateway?: {
    PROTOCOL: number;
    connected: boolean;
    selfId: string | null;
    mapId: string | null;
  };
  [key: string]: unknown;
}

declare global {
  interface Window {
    PNTT_RUNTIME_CONFIG: RuntimeConfig;
    supabase: {
      createClient: (url: string, anonKey: string, options?: Record<string, unknown>) => unknown;
    };
    __ns_: TuTienEngineNamespace;
    __loi_: (error: unknown) => void;
  }
}
