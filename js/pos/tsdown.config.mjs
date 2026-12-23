import { fileURLToPath } from 'node:url';

import { defineConfig } from 'tsdown';

export default defineConfig({
    entry: { index: 'src/index.ts' },
    alias: { '@hyzmat/core': fileURLToPath(new URL('../core/src/index.ts', import.meta.url)) },
    tsconfig: '../../tsconfig.json',
    format: ['esm', 'cjs'],
    platform: 'neutral',
    target: 'es2022',
    dts: true,
    fixedExtension: true,
    failOnWarn: true,
});
