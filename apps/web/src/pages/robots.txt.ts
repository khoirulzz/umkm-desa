import type { APIRoute } from 'astro';
import { isProduction, siteOrigin } from '../lib/server';
export const GET: APIRoute = ({url}) => new Response(isProduction()
  ? 'User-agent: *\nDisallow: /api/\nSitemap: '+new URL('/sitemap.xml',siteOrigin(url)).href+'\n'
  : 'User-agent: *\nDisallow: /\n', {headers:{'Content-Type':'text/plain; charset=utf-8'}});
