import { createHash, randomBytes } from 'node:crypto';
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, readdirSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { once } from 'node:events';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

export const wrangler = 'node_modules/.bin/wrangler';
export const apiConfig = 'apps/api/wrangler.toml';
export const webConfig = 'apps/web/dist/server/wrangler.json';
const checksum = (value) => createHash('sha256').update(value).digest('base64url');

async function availablePort() {
  const server = createServer();
  await new Promise((resolve) => server.listen(0,'127.0.0.1',resolve));
  const {port} = server.address();
  await new Promise((resolve) => server.close(resolve));
  return port;
}

export async function runtime({apiOnly=false, environment='local'} = {}) {
  if (environment !== 'local' && !(['staging','production'].includes(environment) && apiOnly)) throw new Error('Use environment simulation only with the local API worker.');
  mkdirSync(join(process.cwd(),'.wrangler'),{recursive:true});
  const directory = mkdtempSync(join(process.cwd(),'.wrangler','test-'));
  const settings = { ...process.env, WRANGLER_SEND_METRICS:'false', WRANGLER_HIDE_BANNER:'true' };
  let server;
  let log = '';
  function sql(statement) {
    const fixture = join(directory,'fixture.sql');
    writeFileSync(fixture,statement,{mode:0o600});
    execFileSync(wrangler,['d1','execute','pasar-d1-local','--local','-c',apiConfig,'--persist-to',directory,'--file',fixture],
      {env:settings,stdio:'pipe'});
  }
  async function shutdown() {
    if (server?.pid && server.exitCode === null && server.signalCode === null) {
      const exiting = once(server,'exit');
      if (process.platform === 'win32') server.kill();
      else process.kill(-server.pid,'SIGTERM');
      await exiting.catch(() => undefined);
    }
    rmSync(directory,{force:true,recursive:true});
  }
  try {
    // Apply through Wrangler on an isolated database, then provision synthetic identities directly.
    const files = readdirSync('database/migrations').filter((path) => path.endsWith('.sql')).sort();
    const migrationArgs = ['d1','migrations','apply','pasar-d1-local','--local','-c',apiConfig,'--persist-to',directory];
    execFileSync(wrangler,migrationArgs,{env:settings,stdio:'pipe'});
    if (!files.length) throw new Error('No SQL migrations were applied.');
    sql(readFileSync('database/seeds/demo.sql','utf8'));
    const names = ['test-buyer-1','test-buyer-2','demo-seller-1','demo-seller-2','test-admin','test-applicant'];
    const users = Object.fromEntries(names.map((id) => [id,{token:randomBytes(32).toString('base64url'),csrf:randomBytes(32).toString('base64url')}]));
    sql(`INSERT INTO users(id,display_name) VALUES ('test-buyer-1','Pembeli Satu'),('test-buyer-2','Pembeli Dua'),('test-admin','Pengelola Uji'),('test-applicant','Pemilik Uji');
      INSERT INTO village_roles VALUES ('lambanggelun','test-admin','admin');
      UPDATE product_variants SET available_stock=1 WHERE id='demo-var-1';
      ${names.map((id) => `INSERT INTO sessions VALUES ('${checksum(users[id].token)}','${id}','${checksum(users[id].csrf)}',${Date.now()+86_400_000},NULL);`).join('\n')}`);
    const port = await availablePort();
    const base = 'http://127.0.0.1:'+port;
    const configs = apiOnly ? ['-c',apiConfig] : ['-c',webConfig,'-c',apiConfig];
    const variables = environment !== 'local' ? ['--var','ENVIRONMENT:'+environment,'--var','APP_ORIGIN:'+base] : [];
    server = spawn(wrangler,['dev',...configs,...variables,'--ip','127.0.0.1','--port',String(port),'--persist-to',directory],
      {env:settings,detached:process.platform !== 'win32',stdio:['ignore','pipe','pipe']});
    for (const stream of [server.stdout,server.stderr]) stream.on('data',(chunk) => {log=(log+chunk).slice(-12000);});
    const until = Date.now()+300_000;
    let ready = false;
    while (Date.now() < until && server.exitCode === null) {
      try {
        if ((await fetch(base+'/api/v1/config',{signal:AbortSignal.timeout(5000)})).ok) {ready = true;break;}
      }
      catch { /* Wrangler is starting. */ }
      await delay(350);
    }
    if (!ready) throw new Error('Worker did not start.\n'+log);
    async function api(path, { user, method='GET', body, key, origin=base, csrf=true } = {}) {
      const headers = { Origin:origin };
      if (user) {
        headers.Cookie = '__Host-pasar_session='+users[user].token+'; __Host-pasar_csrf='+users[user].csrf;
        if (csrf) headers['X-CSRF-Token'] = users[user].csrf;
      }
      if (key) headers['Idempotency-Key'] = key;
      if (body !== undefined) headers['Content-Type'] = body instanceof Uint8Array ? 'image/png' : 'application/json';
      const response = await fetch(base+'/api/v1'+path,{method,headers,body:body instanceof Uint8Array ? body : JSON.stringify(body)});
      const data = response.headers.get('content-type')?.includes('application/json') ? await response.json() : null;
      return {status:response.status,data:data?.data,problem:data?.error,page:data?.page,headers:response.headers};
    }
    return {api,base,users,sql,close:shutdown,diagnostics:() => log};
  } catch (error) { await shutdown(); throw error; }
}
