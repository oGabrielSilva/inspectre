import { describe, expect, it } from 'vitest'
// The same modules the desktop app uses to build a link: a link made here is a link the app makes.
import { buildShareUrl, encodeReportPayload, LINK_VERSION_PREFIX } from '../../../src/shared/share/codec'
import { buildShareReport, defaultShareOptions, serializeReport } from '../../../src/shared/share/share'
import { benchEntry, BOARD_SERIAL, cpu, graphics, HOSTNAME, mainboard, memory, os } from '../../../src/shared/report/__tests__/fixtures'
import { describeReport, MAX_PAYLOAD_CHARS, openReportLink, reportTranslator } from '~/utils/report-viewer'

function appReport() {
  return buildShareReport(
    {
      data: { os, cpu, mainboard, memory, graphics, bench: benchEntry() },
      errors: [],
      appVersion: '0.3.0',
      locale: 'pt-BR',
      now: new Date('2026-11-29T10:00:00Z'),
    },
    defaultShareOptions(),
  )
}

async function linkOf(json: string): Promise<string> {
  return buildShareUrl(await encodeReportPayload(json))
}

function textOf(sections: ReturnType<typeof describeReport>): string {
  return JSON.stringify(sections)
}

describe('report page: opening a link', () => {
  it('opens a link made by the app and shows the report', async () => {
    const opened = await openReportLink(await linkOf(serializeReport(appReport())))
    expect(opened.ok).toBe(true)
    if (!opened.ok) return
    expect(opened.report.cpu?.name).toBe(cpu.name)
    const sections = describeReport(opened.report, reportTranslator('pt-BR'))
    expect(sections.map(s => s.section)).toEqual(['os', 'cpu', 'mainboard', 'memory', 'graphics', 'bench'])
    expect(textOf(sections)).not.toContain(BOARD_SERIAL)
    expect(textOf(sections)).not.toContain(HOSTNAME)
  })

  it.each([
    ['empty', '', 'format'],
    ['not a report link', 'https://example.com/', 'format'],
    ['from a newer version', `#v9.${'A'.repeat(20)}`, 'version'],
    ['too large', `#${LINK_VERSION_PREFIX}${'A'.repeat(MAX_PAYLOAD_CHARS + 1)}`, 'too-large'],
  ])('refuses a link that is %s', async (_, link, code) => {
    expect(await openReportLink(link)).toEqual({ ok: false, code })
  })

  it('refuses a link that was cut off when copied', async () => {
    const link = await linkOf(serializeReport(appReport()))
    expect(await openReportLink(link.slice(0, -40))).toEqual({ ok: false, code: 'corrupt' })
  })

  it('refuses a link whose content is not a report', async () => {
    expect(await openReportLink(await linkOf('{"format":"outra-coisa"}'))).toEqual({ ok: false, code: 'invalid' })
  })

  it('refuses extreme numbers', async () => {
    const raw = JSON.parse(serializeReport(appReport()))
    raw.cpu.threads = 1e12
    expect(await openReportLink(await linkOf(JSON.stringify(raw)))).toEqual({ ok: false, code: 'invalid' })
  })

  it('shows HTML and script from a link as plain text', async () => {
    const evil = '<img src=x onerror=alert(1)><script>alert(2)</script>'
    const raw = JSON.parse(serializeReport(appReport()))
    raw.cpu.name = evil
    raw.graphics.adapters[0].name = evil
    const opened = await openReportLink(await linkOf(JSON.stringify(raw)))
    expect(opened.ok).toBe(true)
    if (!opened.ok) return
    const sections = describeReport(opened.report, reportTranslator('en'))
    const values = sections.flatMap(s => s.groups.flatMap(g => [g.title, ...g.rows.map(r => r.value)]))
    expect(values.filter(v => v === evil)).toHaveLength(2)
  })

  it('ignores __proto__ keys without touching objects', async () => {
    const json = serializeReport(appReport()).replace('"format"', '"__proto__": { "polluted": true }, "format"')
    const opened = await openReportLink(await linkOf(json))
    expect(opened.ok).toBe(true)
    expect(({} as Record<string, unknown>).polluted).toBeUndefined()
  })
})

describe('report page: labels', () => {
  it.each(['pt-BR', 'en'])('has a %s label for every row and section the report shows', async (locale) => {
    const opened = await openReportLink(await linkOf(serializeReport(appReport())))
    if (!opened.ok) throw new Error(opened.code)
    const t = reportTranslator(locale)
    const sections = describeReport(opened.report, t)
    const keys = sections.flatMap(s => [`share.sections.${s.section}`, ...s.groups.flatMap(g => g.rows.map(r => r.key))])
    expect(keys.filter(key => t(key) === key)).toEqual([])
    expect(textOf(sections)).not.toMatch(/share\.values\.|bench\.workloads\./)
  })

  it('fills placeholders', () => {
    expect(reportTranslator('en')('share.result.size', { chars: 42 })).toBe('42 characters')
  })
})
