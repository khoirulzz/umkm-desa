import { env } from 'cloudflare:workers';
import type { Envelope, PublicConfig } from '@pasar-desa/api-client';

export const isProduction = () => String(env.ENVIRONMENT) === 'production';
export const isDemo = () => env.ENVIRONMENT === 'local';
export const siteOrigin = (request: URL) => env.APP_ORIGIN || request.origin;
export const safeLink = (value?: string | null) => {
  try { return value && new URL(value).protocol === 'https:' ? value : undefined; }
  catch { return undefined; }
};
export const sidUrl = () => safeLink(env.SID_URL);
export const supportUrl = () => safeLink(env.SUPPORT_URL);

export async function market(request: Request, path: string, personal = false) {
  const headers = new Headers();
  if (personal) {
    const cookie = request.headers.get('Cookie');
    if (cookie) headers.set('Cookie', cookie);
  }
  return env.MARKET_API.fetch(new Request(new URL('/api/v1' + path, request.url), { headers }));
}

export async function load<T>(request: Request, path: string, personal = false) {
  try {
    const response = await market(request,path,personal);
    if (!response.ok) return { status: response.status } as const;
    const result = await response.json() as Envelope<T>;
    return { status: response.status, data: result.data, cursor: result.page?.next_cursor ?? null } as const;
  } catch {
    return { status: 503 } as const;
  }
}

export type { PublicConfig };

export function loginUrl(path: string) { return '/masuk?lanjut=' + encodeURIComponent(path); }

export function safeReturn(value: string | null) {
  if (!value || !/^\/(?:keranjang|checkout|akun|jual|admin|bantuan)(?:\/|\?|$)/.test(value) || /[\\\r\n]/.test(value)) return '/akun';
  const target = new URL(value, 'https://pasar.invalid');
  return /^\/(?:keranjang|checkout|akun|jual|admin|bantuan)(?:\/|$)/.test(target.pathname) ? target.pathname + target.search : '/akun';
}
