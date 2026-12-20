import { build } from 'esbuild';
import { createServer } from 'node:http';
import { readFile, readdir } from 'node:fs/promises';
import { once } from 'node:events';

export async function serve() {
  const { outputFiles: [script] } = await build({
    entryPoints: ['tests/compare.mjs'], bundle: true, format: 'esm', write: false,
    define: { 'process.env.NODE_ENV': '"production"' }, external: ['./fixture.js'],
  });
  const css = (await readdir('styles/css')).filter(name => name.endsWith('.css') && name !== 'core.css');
  const styles = await Promise.all(['core.css', ...css].map(name => readFile('styles/css/' + name, 'utf8')));
  const files = new Map([
    ['/', ['text/html', '<!doctype html><meta charset="utf-8"><title>Parity</title><link rel="icon" href="data:,"><link rel="stylesheet" href="/styles.css"><style>body{display:grid;grid-template-columns:repeat(2,calc(50% - 6px));gap:12px}main>div{margin:8px}output{grid-column:1/-1;white-space:pre-wrap}*,*::before,*::after{animation-play-state:paused!important;transition:none!important}</style><output></output><main id="react"></main><script src="/compare.js" type="module"></script>']],
    ['/compare.js', ['text/javascript', script.contents]],
    ['/fixture.js', ['text/javascript', await readFile('target/fixture/fixture.js')]],
    ['/fixture_bg.wasm', ['application/wasm', await readFile('target/fixture/fixture_bg.wasm')]],
    ['/styles.css', ['text/css', styles.join('\n')]],
  ]);
  const server = createServer((req, res) => {
    const route = files.get(new URL(req.url, 'http://localhost').pathname);
    if (!route) { res.writeHead(404).end(); return; }
    res.writeHead(200, { 'Content-Type': route[0], 'Cache-Control': 'no-store' });
    res.end(route[1]);
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  return { server, url: `http://127.0.0.1:${server.address().port}/` };
}

if (import.meta.main) console.log((await serve()).url);
