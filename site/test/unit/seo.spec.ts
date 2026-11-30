import { describe, expect, it } from 'vitest'
import raw from '../fixtures/github-releases.json'
import { message } from '../support/locales'
import { FAQ_IDS, faqKeys } from '~/utils/faq'
import { latestStable, mapReleases } from '~~/shared/utils/releases'
import { absoluteUrl, breadcrumbJsonLd, faqPageJsonLd, headLinks, megabytes, robotsTxt, sitemapXml, SITE_PAGES, softwareApplicationJsonLd } from '~~/shared/utils/seo'
import { llmsTxt } from '~~/shared/utils/llms'

const base = 'https://ogabrielsilva.github.io/inspectre/'

describe('absoluteUrl', () => {
  it.each([
    ['/', base],
    ['', base],
    ['/en', `${base}en/`],
    ['/en/', `${base}en/`],
    ['/inspectre/en', `${base}en/`],
    ['og/og.png', `${base}og/og.png`],
  ])('%s gives %s (the project path exactly once, pages end in a slash)', (path, url) => {
    expect(absoluteUrl(path)).toBe(url)
  })
})

describe('headLinks', () => {
  it('points canonical, hreflang and x-default at absolute URLs', () => {
    expect(headLinks('/en', { 'pt-BR': '/', 'en': '/en' })).toEqual([
      { rel: 'canonical', href: `${base}en/` },
      { rel: 'alternate', hreflang: 'pt-BR', href: base },
      { rel: 'alternate', hreflang: 'en', href: `${base}en/` },
      { rel: 'alternate', hreflang: 'x-default', href: base },
    ])
  })
})

describe('softwareApplicationJsonLd', () => {
  const input = { description: 'x', locale: 'pt-BR', screenshots: [] }

  it('describes a free MIT app by Gabriel Silva, with the latest version and its Windows installer', () => {
    expect(softwareApplicationJsonLd({ ...input, release: latestStable(mapReleases(raw)) })).toMatchObject({
      name: 'Inspectre',
      license: 'https://opensource.org/licenses/MIT',
      isAccessibleForFree: true,
      author: { name: 'Gabriel Silva', url: 'https://github.com/oGabrielSilva' },
      softwareVersion: '0.2.0',
      downloadUrl: expect.stringContaining('Inspectre_0.2.0_x64-setup.exe'),
      fileSize: '4 MB',
    })
  })

  it('leaves version fields out without a release', () => {
    expect(softwareApplicationJsonLd({ ...input, release: null })).not.toHaveProperty('softwareVersion')
  })
})

describe('faqPageJsonLd', () => {
  it('has every visible question with its answer, in both languages', () => {
    for (const code of ['pt-BR', 'en'] as const) {
      const items = FAQ_IDS.map(id => ({ question: message(code, faqKeys(id).question)!, answer: message(code, faqKeys(id).answer)! }))
      expect(items.every(item => item.question && item.answer)).toBe(true)
      expect((faqPageJsonLd(items) as { mainEntity: unknown[] }).mainEntity).toHaveLength(FAQ_IDS.length)
    }
  })
})

describe('sitemap, robots and llms.txt', () => {
  it('lists both languages with hreflang alternates', () => {
    const xml = sitemapXml(SITE_PAGES)
    expect(xml).toContain(`<loc>${base}</loc>`)
    expect(xml).toContain(`<loc>${base}en/</loc>`)
    expect(xml).toContain(`hreflang="x-default" href="${base}"`)
  })

  it('lists the releases page in both languages', () => {
    const xml = sitemapXml(SITE_PAGES)
    expect(xml).toContain(`<loc>${base}versoes/</loc>`)
    expect(xml).toContain(`<loc>${base}en/releases/</loc>`)
  })

  it('describes the releases page as a breadcrumb under the home page', () => {
    expect(breadcrumbJsonLd([{ name: 'Inspectre', path: '/' }, { name: 'Versões', path: '/versoes' }])).toMatchObject({
      '@type': 'BreadcrumbList',
      'itemListElement': [{ position: 1, item: base }, { position: 2, item: `${base}versoes/` }],
    })
  })

  it('keeps the share-link page out of the sitemap', () => {
    const xml = sitemapXml(SITE_PAGES)
    expect(xml).not.toMatch(/\/r\/?[<"]/)
  })

  it('robots.txt names the sitemap', () => {
    expect(robotsTxt()).toContain(`Sitemap: ${base}sitemap.xml`)
  })

  it('llms.txt states the limits and names no other program', () => {
    const text = llmsTxt('https://example.test/setup.exe', '0.2.0')
    expect(text).toContain('Latest version: 0.2.0.')
    expect(text).not.toMatch(/cpu-?z|cpuid\s+inc|inspired/i)
    expect(text).not.toMatch(/google fonts|iconify/i)
    expect(text).not.toMatch(/no network request/i)
    expect(text).toMatch(/asks GitHub once a day whether a new version exists/)
    expect(text).toContain('N/A')
    expect(text).not.toMatch(/\S+@\S+\.\S+/)
  })

  it('megabytes rounds like Windows and never shows 0 MB', () => {
    expect(megabytes(3_981_963)).toBe('4 MB')
    expect(megabytes(10)).toBe('1 MB')
  })
})
