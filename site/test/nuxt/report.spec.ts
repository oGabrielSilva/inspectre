// @vitest-environment nuxt
import { mountSuspended } from '@nuxt/test-utils/runtime'
import { flushPromises } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { buildShareUrl, encodeReportPayload } from '../../../src/shared/share/codec'
import { buildShareReport, defaultShareOptions, serializeReport } from '../../../src/shared/share/share'
import { benchEntry, BOARD_SERIAL, cpu, graphics, mainboard, memory, os } from '../../../src/shared/report/__tests__/fixtures'
import ReportPage from '~/pages/r.vue'

function appJson(mutate?: (raw: { cpu: { name: string } }) => void): string {
  const report = buildShareReport(
    {
      data: { os, cpu, mainboard, memory, graphics, bench: benchEntry() },
      errors: [],
      appVersion: '0.3.0',
      locale: 'pt-BR',
      now: new Date('2026-11-29T10:00:00Z'),
    },
    defaultShareOptions(),
  )
  const raw = JSON.parse(serializeReport(report))
  mutate?.(raw)
  return JSON.stringify(raw)
}

async function open(hash: string) {
  window.location.hash = hash
  const page = await mountSuspended(ReportPage)
  await flushPromises()
  await new Promise(resolve => setTimeout(resolve, 20))
  await flushPromises()
  return page
}

async function hashOf(json: string): Promise<string> {
  return new URL(buildShareUrl(await encodeReportPayload(json))).hash
}

afterEach(() => {
  window.location.hash = ''
})

describe('share-link page', () => {
  it('shows a report made by the app, with the self-reported badge', async () => {
    const page = await open(await hashOf(appJson()))
    expect(page.find('[data-report-state="ok"]').exists()).toBe(true)
    expect(page.find('[data-self-reported]').exists()).toBe(true)
    expect(page.findAll('[data-report-section]').map(s => s.attributes('data-report-section')))
      .toEqual(['os', 'cpu', 'mainboard', 'memory', 'graphics', 'bench'])
    expect(page.text()).toContain(cpu.name)
    expect(page.text()).not.toContain(BOARD_SERIAL)
    expect(page.findAll('h1')).toHaveLength(1)
  })

  it('says so when the link has no report', async () => {
    const page = await open('')
    expect(page.find('[data-report-error="empty"]').exists()).toBe(true)
  })

  it('says so when the link is from a newer version', async () => {
    const page = await open('#v2.AAAA')
    expect(page.find('[data-report-error="version"]').exists()).toBe(true)
  })

  it('renders HTML and script from a link as text, never as elements', async () => {
    const evil = '<img src=x onerror="window.hacked=1"><script>window.hacked=2</script>'
    const page = await open(await hashOf(appJson((raw) => {
      raw.cpu.name = evil
    })))
    expect(page.text()).toContain(evil)
    expect(page.find('img[src="x"]').exists()).toBe(false)
    expect(page.find('[data-report-state="ok"] script').exists()).toBe(false)
    expect((window as unknown as { hacked?: number }).hacked).toBeUndefined()
  })

  it('opens nothing in a new tab', async () => {
    const page = await open(await hashOf(appJson()))
    expect(page.findAll('a[target="_blank"]')).toHaveLength(0)
  })

  it('asks search engines not to index it', async () => {
    await open('')
    await new Promise(resolve => setTimeout(resolve, 50))
    expect(document.head.querySelector('meta[name="robots"]')?.getAttribute('content')).toBe('noindex, nofollow')
  })
})
