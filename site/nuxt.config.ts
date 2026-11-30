// Landing page of Inspectre: rendered to static HTML by `nuxt generate` and published on GitHub Pages.
// UI rules follow the Caixa-Preta landing page (Nuxt UI, square corners, bundled fonts and Material Symbols icons,
// pt-BR and en, JSON-LD); the palette, the name and the icon are Inspectre's own.
// Explicit import (instead of the auto-import) so tests can load this file outside Nuxt.
import { defineNuxtConfig } from 'nuxt/config'
import { defaultLocale, siteLocales } from './i18n/site-locales'
import { isReportRoute, withReportCsp } from './shared/utils/report-csp'
import { BASE_PATH, SITE_URL } from './shared/utils/site'

export default defineNuxtConfig({
  modules: ['@nuxt/ui', '@nuxtjs/i18n', '@nuxt/eslint', '@nuxt/test-utils/module'],

  // Every page is rendered to HTML at build time: search engines and AI crawlers read the content without JavaScript.
  ssr: true,

  // Folders group components by area (home/, shared/); names stay as written.
  components: [{ path: '~/components', pathPrefix: false }],

  devtools: { enabled: true },

  app: {
    baseURL: BASE_PATH,
    head: {
      link: [
        { rel: 'icon', type: 'image/png', href: `${BASE_PATH}icon.png` },
        { rel: 'icon', href: `${BASE_PATH}favicon.ico`, sizes: '48x48' },
      ],
    },
  },

  css: ['~/assets/css/main.css'],

  // Menu links (#o-que-mostra, #download…) glide to their section instead of jumping.
  router: {
    options: { scrollBehaviorType: 'smooth' },
  },

  // Same light/dark choice as the app: follows the system.
  colorMode: {
    preference: 'system',
  },

  // site/ is its own project inside the app repository. Without this, Nuxt takes the git root as the workspace and
  // its generated tsconfig type-checks the app's config files (../vitest.config.ts), whose packages site/ does not
  // install.
  workspaceDir: '.',

  compatibilityDate: '2026-11-28',

  nitro: {
    prerender: {
      crawlLinks: true,
      // /r and /en/r open share links; they are linked from nowhere and stay out of the sitemap.
      routes: ['/', '/en', '/versoes', '/en/releases', '/r', '/en/r', '/sitemap.xml', '/robots.txt', '/llms.txt'],
    },
    hooks: {
      // The share-link page gets a strict Content-Security-Policy in a <meta> tag (GitHub Pages sends no headers).
      'prerender:generate'(route) {
        if (isReportRoute(route.route) && typeof route.contents === 'string') {
          route.contents = withReportCsp(route.contents)
        }
      },
    },
  },

  // The share-link page imports the desktop app's link decoder from ../src (see app/utils/report-viewer.ts).
  vite: {
    server: {
      fs: { allow: ['.', '../src/shared', '../src/i18n/locales'] },
    },
  },

  typescript: {
    strict: true,
  },

  eslint: {
    config: { stylistic: true },
  },

  // Theme fonts (main.css) are downloaded at build time and served from /_fonts: the page never calls a font CDN.
  fonts: {
    defaults: { weights: [400, 500, 700, 800] },
  },

  i18n: {
    defaultLocale,
    strategy: 'prefix_except_default',
    // Canonical and hreflang links are built by usePageSeo (headLinks): i18n would repeat the project path.
    baseUrl: SITE_URL.replace(/\/$/, ''),
    locales: [...siteLocales],
    detectBrowserLanguage: false,
    customRoutes: 'config',
    pages: {
      releases: { 'pt-BR': '/versoes', 'en': '/releases' },
    },
  },

  // Icons are bundled at build time: the page never calls the Iconify API.
  icon: {
    provider: 'none',
    fallbackToApi: false,
    clientBundle: {
      scan: true,
      // The scan reads components only: icons named in app/utils (platforms.ts) are listed here.
      icons: [
        'material-symbols:desktop-windows-outline-rounded',
        'material-symbols:laptop-windows-outline-rounded',
        'material-symbols:terminal-rounded',
      ],
    },
  },
})
