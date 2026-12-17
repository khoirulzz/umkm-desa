import type { ApiProblem, Envelope } from '@pasar-desa/api-client';

export class ApiError extends Error {
  constructor(public status: number, public problem: ApiProblem) { super(problem.message); }
}

export function csrfCookie() {
  return document.cookie.split('; ').find((cookie) => cookie.startsWith('__Host-pasar_csrf='))?.split('=')[1] ?? '';
}

export async function request<T>(path: string, options: { method?: string; body?: unknown; key?: string } = {}) {
  const method = options.method ?? 'GET';
  const headers = new Headers();
  const isBinary = options.body instanceof Blob;
  if (method !== 'GET') headers.set('X-CSRF-Token',csrfCookie());
  if (options.body !== undefined) headers.set('Content-Type',isBinary ? (options.body as Blob).type : 'application/json');
  if (options.key) headers.set('Idempotency-Key',options.key);
  const result = await fetch('/api/v1' + path, {
    method, headers, cache: 'no-store', signal: AbortSignal.timeout(20_000),
    body: options.body === undefined ? undefined : isBinary ? options.body as Blob : JSON.stringify(options.body),
  });
  const payload = await result.json() as Envelope<T> & { error?: ApiProblem };
  if (!result.ok) throw new ApiError(result.status,payload.error ?? {
    code:'UNAVAILABLE',message:'Layanan sedang tidak tersedia. Coba lagi.',fields:{},request_id:result.headers.get('X-Request-Id') ?? '',
  });
  return payload;
}

export const errorMessage = (error: unknown) => error instanceof ApiError
  ? error.message : 'Koneksi terputus atau layanan sedang tidak tersedia. Coba lagi.';

export const money = (amount: number) => 'Rp' + new Intl.NumberFormat('id-ID').format(amount);

export const dateTime = (date: string) => new Intl.DateTimeFormat('id-ID',{
  dateStyle:'medium',timeStyle:'short',timeZone:'Asia/Jakarta',
}).format(new Date(date)) + ' WIB';

export const orderStatus: Record<string,string> = {
  pending:'Menunggu konfirmasi toko',accepted:'Pesanan diterima',preparing:'Sedang disiapkan',
  ready_for_pickup:'Siap diambil',out_for_delivery:'Dalam pengantaran',completed:'Pesanan selesai',
  rejected:'Pesanan ditolak',cancelled:'Pesanan dibatalkan',expired:'Konfirmasi kedaluwarsa',
};
export const paymentStatus: Record<string,string> = { unpaid:'Belum dibayar',paid:'Tunai diterima',void:'Tidak perlu dibayar' };
export const storeStatus: Record<string,string> = { pending:'Menunggu verifikasi',active:'Aktif',rejected:'Pengajuan dikembalikan',suspended:'Ditangguhkan' };
export const productStatus: Record<string,string> = { draft:'Draf',published:'Terbit',archived:'Diarsipkan',blocked:'Diblokir' };

export function track(event: 'cart_add' | 'checkout_start') {
  void request('/analytics/events',{method:'POST',body:{event}}).catch(() => undefined);
}
