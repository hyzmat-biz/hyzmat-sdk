import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vitest/config';

export default defineConfig({
    resolve: { alias: { '@hyzmat/core': fileURLToPath(new URL('./js/core/src/index.ts', import.meta.url)) } },
    test: { include: ['js/*/test/**/*.test.ts'] },
});
