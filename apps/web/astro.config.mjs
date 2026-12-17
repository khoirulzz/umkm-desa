import { defineConfig, sessionDrivers } from 'astro/config';
import cloudflare from '@astrojs/cloudflare';
import svelte from '@astrojs/svelte';

export default defineConfig({
  output: 'server',
  session: { driver: sessionDrivers.memory() },
  adapter: cloudflare({ imageService: 'passthrough' }),
  integrations: [svelte()],
});
