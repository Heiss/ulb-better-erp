// Client build for the clickable preview (okf/ops/preview.md): relative paths, no Laravel plugin,
// so the bundle runs from any folder, such as an artifact.
import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite-plus';

export default defineConfig({
    root: new URL('../..', import.meta.url).pathname,
    base: './',
    publicDir: false,
    plugins: [inertia(), react(), tailwindcss()],
    build: {
        outDir: process.env.PREVIEW_OUT ? `${process.env.PREVIEW_OUT}/build` : 'storage/preview/build',
        emptyOutDir: true,
        manifest: true,
        rollupOptions: { input: 'resources/js/app.tsx' },
    },
});
