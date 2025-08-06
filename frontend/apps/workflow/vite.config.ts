import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'
import federation from '@originjs/vite-plugin-federation'
import path from 'path'

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [
    react(),
    federation({
      name: 'workflow',
      filename: 'remoteEntry.js',
      exposes: {
        './App': './src/App',
        './WorkflowList': './src/components/WorkflowList',
        './ExecutionViewer': './src/components/ExecutionViewer',
        './TemplateManager': './src/components/TemplateManager',
        './ActivityTracker': './src/components/ActivityTracker',
      },
      shared: {
        react: {
          singleton: true,
          strictVersion: true,
          requiredVersion: '^18.2.0',
        },
        'react-dom': {
          singleton: true,
          strictVersion: true,
          requiredVersion: '^18.2.0',
        },
        'react-router-dom': {
          singleton: true,
          strictVersion: true,
          requiredVersion: '^6.20.1',
        },
        '@tanstack/react-query': {
          singleton: true,
          strictVersion: true,
          requiredVersion: '^5.8.4',
        },
        zustand: {
          singleton: true,
          strictVersion: true,
          requiredVersion: '^4.4.7',
        },
        '@adx-core/ui-components': {
          singleton: true,
          import: '@adx-core/ui-components',
        },
        '@adx-core/api-client': {
          singleton: true,
          import: '@adx-core/api-client',
        },
      },
    }),
  ],
  resolve: {
    alias: {
      '@': path.resolve(__dirname, './src'),
      '@ui': path.resolve(__dirname, '../../shared/ui-components/src'),
      '@api': path.resolve(__dirname, '../../shared/api-client/src'),
    },
  },
  server: {
    port: 3002,
    host: true,
    cors: true,
  },
  preview: {
    port: 3002,
    host: true,
  },
  build: {
    target: 'esnext',
    minify: false,
    cssCodeSplit: false,
    rollupOptions: {
      external: [],
    },
  },
  css: {
    postcss: {
      plugins: [
        require('tailwindcss'),
        require('autoprefixer'),
      ],
    },
  },
  define: {
    __APP_VERSION__: JSON.stringify(process.env.npm_package_version),
    __BUILD_TIME__: JSON.stringify(new Date().toISOString()),
  },
  optimizeDeps: {
    include: [
      'react',
      'react-dom',
      'react-router-dom',
      '@tanstack/react-query',
      'zustand',
    ],
  },
})
