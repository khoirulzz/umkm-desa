import type { APIRoute } from 'astro';
import { load, siteOrigin } from '../lib/server';
const escape = (text:string) => text.replace(/[&<>"']/g,(character) => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&apos;'}[character] ?? character));
export const GET: APIRoute = async ({request,url}) => {
  const base = siteOrigin(url);
  const paths:{path:string;updated_at?:string}[] = ['/','/produk','/toko','/tentang','/panduan','/bantuan'].map((path) => ({path}));
  let cursor:string|null = null;
  do {
    const params = new URLSearchParams({limit:'50'});
    if (cursor) params.set('cursor',cursor);
    const result = await load<{path:string;updated_at?:string}[]>(request,'/catalog/sitemap?'+params);
    if (result.status !== 200 || paths.length > 5000 || (cursor && result.cursor === cursor)) {
      return new Response('Sitemap sedang tidak tersedia.',{status:503,headers:{'Cache-Control':'no-store'}});
    }
    paths.push(...(result.data ?? []));
    cursor = result.cursor ?? null;
  } while (cursor);
  const xml = paths.map((row) => '<url><loc>'+escape(new URL(row.path,base).href)+'</loc>'
    +(row.updated_at ? '<lastmod>'+escape(row.updated_at)+'</lastmod>' : '')+'</url>').join('');
  return new Response('<?xml version="1.0" encoding="UTF-8"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'+xml+'</urlset>',
    {headers:{'Content-Type':'application/xml; charset=utf-8','Cache-Control':'public, max-age=60'}});
};
