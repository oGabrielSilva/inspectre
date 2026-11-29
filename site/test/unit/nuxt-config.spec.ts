import { describe, expect, it } from 'vitest'
import config from '~~/nuxt.config'

describe('site nuxt.config', () => {
  it('is served from the GitHub Pages project path', () => {
    expect(config.app?.baseURL).toBe('/inspectre/')
  })

  it('treats site/ as its own workspace, so typecheck never pulls in config files of the app at the root', () => {
    expect(config.workspaceDir).toBe('.')
  })

  it('renders every page to HTML at build time (SEO)', () => {
    expect(config.ssr).toBe(true)
  })

  it('keeps pt-BR at / and puts English under /en/', () => {
    expect(config.i18n).toMatchObject({ strategy: 'prefix_except_default', defaultLocale: 'pt-BR' })
  })

  it('bundles the icons instead of calling the Iconify API', () => {
    expect(config.icon).toMatchObject({ provider: 'none', fallbackToApi: false })
  })

  it('bundles every icon named outside components (the scan reads components only)', async () => {
    const { PLATFORMS } = await import('~/utils/platforms')
    const icon = config.icon
    const bundled = (icon && icon.clientBundle?.icons) || []
    for (const { icon: name } of PLATFORMS) {
      expect(bundled).toContain(name.replace(/^i-material-symbols-/, 'material-symbols:'))
    }
  })

  it('prerenders the releases page in both languages', () => {
    expect(config.nitro?.prerender?.routes).toEqual(expect.arrayContaining(['/versoes', '/en/releases']))
  })

  it('prerenders the sitemap, robots.txt and llms.txt', () => {
    expect(config.nitro?.prerender?.routes).toEqual(expect.arrayContaining(['/sitemap.xml', '/robots.txt', '/llms.txt']))
  })
})
