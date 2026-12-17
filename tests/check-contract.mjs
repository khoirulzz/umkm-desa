import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import SwaggerParser from '@apidevtools/swagger-parser';

const contract = await SwaggerParser.validate('contracts/openapi.yaml');
const routes = await readFile('apps/api/src/lib.rs','utf8');
for (const [path, methods] of Object.entries(contract.paths)) {
  for (const method of Object.keys(methods)) {
    if (method === 'parameters') continue;
    const first = path.split('/')[1];
    assert.ok(routes.includes('"'+first+'"'), 'Missing route namespace for '+method+' '+path);
  }
}
console.log('OpenAPI validated for '+Object.keys(contract.paths).length+' paths.');
