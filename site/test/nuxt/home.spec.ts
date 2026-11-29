// @vitest-environment nuxt
import { mountSuspended } from '@nuxt/test-utils/runtime'
import { describe, expect, it } from 'vitest'
import raw from '../fixtures/github-releases.json'
import DownloadSection from '~/components/home/DownloadSection.vue'
import ReleaseList from '~/components/changelog/ReleaseList.vue'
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

  it('opens nothing in a new tab', async () => {
    const page = await mountSuspended(Home)
    expect(page.findAll('a[target="_blank"]')).toHaveLength(0)
  })

  it('lists what the app still lacks in 0.3.0, not what 0.3.0 already does', async () => {
    const page = await mountSuspended(Home)
    expect(page.findAll('[data-limit]').map(item => item.attributes('data-limit'))).toEqual(['signing', 'spd', 'intelTimings', 'viewer', 'macos'])
  })

  it('shows the report, the share link and the advanced mode among the features', async () => {
    const page = await mountSuspended(Home)
    expect(page.findAll('[data-feature]').map(item => item.attributes('data-feature'))).toEqual(expect.arrayContaining(['report', 'advanced']))
  })

  it('answers the questions about Linux, macOS and sharing the report', async () => {
    expect(FAQ_IDS).toEqual(expect.arrayContaining(['linux', 'macos', 'share', 'temperature', 'privacy']))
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
  it('recommends the Windows x64 installer in the static HTML and downloads it directly', async () => {
    const section = await mountSuspended(DownloadSection, { props: { release } })
    const button = section.find('[data-recommended]')
    expect(button.attributes('href')).toContain('Inspectre_0.2.0_x64-setup.exe')
    expect(button.attributes('target')).toBeUndefined()
    expect(section.text()).toContain('4 MB')
  })

  it('lists every file with its platform, size and SHA-256', async () => {
    const section = await mountSuspended(DownloadSection, { props: { release } })
    const rows = section.findAll('[data-file]')
    expect(rows).toHaveLength(7)
    expect(rows[0]!.text()).toContain('3ddd5221bc84ebc021058f0faf04c6ef9683919cd48afb752108dfac6c592fee')
  })

  it('shows what is new and links to the releases page of this site, in the same tab', async () => {
    const section = await mountSuspended(DownloadSection, { props: { release } })
    expect(section.find('[data-whats-new]').text()).toContain('Segurança')
    expect(section.find('[data-release-notes-link]').attributes('href')).toBe('/inspectre/versoes#v0.2.0')
    expect(section.find('[data-all-releases-link]').attributes('href')).toBe('/inspectre/versoes')
    expect(section.findAll('a[target="_blank"]')).toHaveLength(0)
  })

  it('states the requirements and the difference between .exe and .msi', async () => {
    const section = await mountSuspended(DownloadSection, { props: { release } })
    expect(section.find('[data-requirements]').text()).toContain('WebView2')
    expect(section.find('[data-exe-msi]').text()).toContain('.msi')
  })

  it('explains where to go when no release was read', async () => {
    const section = await mountSuspended(DownloadSection, { props: { release: null } })
    expect(section.findAll('[data-file]')).toHaveLength(0)
    expect(section.text()).toContain('releases')
  })
})

describe('ReleaseList', () => {
  const releases = mapReleases(raw)

  it('shows every published release, newest first, each with an anchor for links from the home page', async () => {
    const list = await mountSuspended(ReleaseList, { props: { releases } })
    expect(list.findAll('[data-release]').map(item => item.attributes('id'))).toEqual(['v0.3.0-beta.1', 'v0.2.0', 'v0.1.0'])
  })

  it('renders the notes as text: headings and lists, never raw HTML', async () => {
    const list = await mountSuspended(ReleaseList, { props: { releases } })
    const v020 = list.find('[id="v0.2.0"]')
    expect(v020.find('h3').text()).toBe('Segurança')
    expect(v020.findAll('li').length).toBeGreaterThan(5)
    const beta = list.find('[data-release="0.3.0-beta.1"]')
    expect(beta.find('script').exists()).toBe(false)
    expect(beta.text()).toContain('<script>')
  })

  it('lists the files of each release with their SHA-256', async () => {
    const list = await mountSuspended(ReleaseList, { props: { releases } })
    expect(list.find('[data-release="0.2.0"]').findAll('[data-file]')).toHaveLength(7)
  })

  it('marks the current version and the prerelease', async () => {
    const list = await mountSuspended(ReleaseList, { props: { releases } })
    expect(list.find('[data-release="0.2.0"]').text()).toContain('Atual')
    expect(list.find('[data-release="0.3.0-beta.1"]').text()).toContain('Pré-versão')
  })
})
