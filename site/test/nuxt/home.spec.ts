// @vitest-environment nuxt
import { mountSuspended } from '@nuxt/test-utils/runtime'
import { describe, expect, it } from 'vitest'
import raw from '../fixtures/github-releases.json'
import DownloadSection from '~/components/home/DownloadSection.vue'
import HomeHero from '~/components/home/HomeHero.vue'
import Home from '~/pages/index.vue'
import { FAQ_IDS } from '~/utils/faq'
import { latestStable, mapReleases } from '~~/shared/utils/releases'

const release = latestStable(mapReleases(raw))

/** JSON-LD blocks the page put in <head>, after unhead flushed them. */
async function jsonLdTypes(): Promise<string[]> {
  await new Promise(resolve => setTimeout(resolve, 50))
  return [...document.head.querySelectorAll('script[type="application/ld+json"]')]
    .map(script => (JSON.parse(script.textContent ?? '{}') as { '@type': string })['@type'])
}

describe('home page', () => {
  it('has exactly one h1', async () => {
    const page = await mountSuspended(Home)
    expect(page.findAll('h1')).toHaveLength(1)
  })

  it('shows every FAQ question', async () => {
    const page = await mountSuspended(Home)
    expect(page.findAll('[data-faq-question]')).toHaveLength(FAQ_IDS.length)
  })

  it('describes the app, the site and the FAQ as JSON-LD', async () => {
    await mountSuspended(Home)
    expect(await jsonLdTypes()).toEqual(expect.arrayContaining(['WebSite', 'SoftwareApplication', 'FAQPage']))
  })

  it('gives every image alt text and a size (no layout shift)', async () => {
    const page = await mountSuspended(Home)
    const images = page.findAll('img')
    expect(images.length).toBeGreaterThan(0)
    for (const image of images) {
      expect(image.attributes('alt'), image.attributes('src')).toBeDefined()
      expect(image.attributes('width'), image.attributes('src')).toBeTruthy()
      expect(image.attributes('height'), image.attributes('src')).toBeTruthy()
    }
  })

  it('says what the app does not do yet', async () => {
    const page = await mountSuspended(Home)
    expect(page.find('#limites').text()).toContain('N/A')
  })
})

describe('HomeHero', () => {
  it('downloads the Windows x64 installer, naming the version and size', async () => {
    const hero = await mountSuspended(HomeHero, { props: { release } })
    const button = hero.find('[data-primary-download]')
    expect(button.attributes('href')).toContain('Inspectre_0.2.0_x64-setup.exe')
    expect(hero.text()).toContain('0.2.0')
    expect(hero.text()).toContain('4 MB')
  })

  it('points at the releases page when no release was read', async () => {
    const hero = await mountSuspended(HomeHero, { props: { release: null } })
    expect(hero.find('[data-primary-download]').attributes('href')).toBe('https://github.com/oGabrielSilva/inspectre/releases')
  })
})

describe('DownloadSection', () => {
  it('groups the seven installers by platform', async () => {
    const section = await mountSuspended(DownloadSection, { props: { release } })
    expect(section.findAll('[data-platform]').map(group => group.attributes('data-platform'))).toEqual(['windows-x64', 'windows-arm64', 'linux'])
    expect(section.findAll('[data-platform] a')).toHaveLength(7)
    expect(section.find('[data-release-version]').text()).toContain('0.2.0')
  })

  it('explains where to go when no release was read', async () => {
    const section = await mountSuspended(DownloadSection, { props: { release: null } })
    expect(section.findAll('[data-platform]')).toHaveLength(0)
    expect(section.text()).toContain('releases')
  })
})
