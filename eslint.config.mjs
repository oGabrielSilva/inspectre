import js from '@eslint/js';
import tseslint from 'typescript-eslint';
import pluginVue from 'eslint-plugin-vue';
import vueParser from 'vue-eslint-parser';
import prettier from 'eslint-config-prettier';
import globals from 'globals';

export default [
  {
    ignores: [
      'dist/**',
      'node_modules/**',
      'src-tauri/target/**',
      'src-tauri/gen/**',
      'src/shared/generated/**',
      'auto-imports.d.ts',
      'components.d.ts',
      // The landing page is its own Nuxt project, with its own ESLint config (site/eslint.config.mjs).
      'site/**',
    ],
  },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  ...pluginVue.configs['flat/recommended'],
  {
    files: ['**/*.vue'],
    languageOptions: {
      parser: vueParser,
      parserOptions: {
        parser: tseslint.parser,
        sourceType: 'module',
      },
    },
  },
  {
    languageOptions: {
      globals: {
        ...globals.browser,
        useToast: 'readonly',
        useAppConfig: 'readonly',
        useFormField: 'readonly',
        useOverlay: 'readonly',
        useKbd: 'readonly',
        useResizable: 'readonly',
        useScrollShadow: 'readonly',
        useScrollspy: 'readonly',
        useFileUpload: 'readonly',
        useContentSearch: 'readonly',
        defineLocale: 'readonly',
        extendLocale: 'readonly',
        defineShortcuts: 'readonly',
        extractShortcuts: 'readonly',
      },
    },
    rules: {
      'no-console': 'warn',
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/no-unused-vars': ['error', { argsIgnorePattern: '^_' }],
    },
  },
  {
    files: ['scripts/**/*.mjs'],
    languageOptions: {
      globals: globals.node,
    },
    rules: {
      'no-console': 'off',
    },
  },
  {
    // Testes de componente declaram stubs mínimos do Nuxt UI no próprio arquivo.
    files: ['src/**/__tests__/**/*.ts'],
    rules: {
      'vue/one-component-per-file': 'off',
      'vue/require-default-prop': 'off',
    },
  },
  {
    files: ['src/utils/logger.ts'],
    rules: {
      'no-console': 'off',
    },
  },
  prettier,
];
