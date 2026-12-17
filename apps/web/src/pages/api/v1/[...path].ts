import type { APIRoute } from 'astro';
import { env } from 'cloudflare:workers';

const allowed = new Set(['cookie','origin','content-type','content-length','x-csrf-token','idempotency-key','cf-connecting-ip']);

export const ALL: APIRoute = async ({ request, url }) => {
  if (['/api/v1/ready','/api/v1/health'].includes(url.pathname)) return new Response(null,{ status:404 });
  const headers = new Headers();
  request.headers.forEach((value,key) => { if (allowed.has(key)) headers.set(key,value); });
  try {
    return await env.MARKET_API.fetch(new Request(url, { method:request.method, headers, body:request.body, redirect:'manual' }));
  } catch {
    return Response.json({error:{code:'UNAVAILABLE',message:'Layanan sedang tidak tersedia. Coba lagi.',fields:{},request_id:crypto.randomUUID()}},
      {status:503,headers:{'Cache-Control':'no-store'}});
  }
};
