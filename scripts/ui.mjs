import { build } from 'esbuild';
import { copyFile, mkdir } from 'node:fs/promises';

const type = process.env.SRT_BUILD_TYPE ?? 'test';
if (!['test', 'release'].includes(type)) throw new Error('Invalid build type');
const output = `build/${type}/.work/ui`;
await mkdir(output, { recursive: true });
await copyFile('frontend/index.html', output + '/index.html');
await build({
  entryPoints: ['frontend/bridge.ts', 'frontend/theme-init.js', 'frontend/styles.css'],
  outdir: output,
  bundle: true,
  minify: true,
  format: 'esm',
  target: 'edge110',
  loader: { '.woff2': 'file' },
  legalComments: 'eof'
});
