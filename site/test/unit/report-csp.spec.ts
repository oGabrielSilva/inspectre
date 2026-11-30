import { createHash } from 'node:crypto'
import { describe, expect, it } from 'vitest'
import { isReportRoute, REPORT_CSP_MARKER, withReportCsp } from '~~/shared/utils/report-csp'

const sha = (code: string) => `'sha256-${createHash('sha256').update(code, 'utf8').digest('base64')}'`

const page = [
  '<!DOCTYPE html><html lang="pt-BR"><head><meta charset="utf-8">',
  '<script>window.__NUXT__={};window.__NUXT__.config={a:1}</script>',
  '<script type="module" src="/inspectre/_nuxt/entry.js" crossorigin></script>',
  '<script type="application/json" id="__NUXT_DATA__">[1,2]</script>',
  '<script type="application/ld+json">{"@type":"WebPage"}</script>',
  '<style>body{color:red}</style>',
  '</head><body><div id="__nuxt"></div><script>console.log(1)</script></body></html>',
].join('')

function policy(html: string): string {
  const match = /<meta http-equiv="Content-Security-Policy" content="([^"]+)"/.exec(html)
  expect(match).not.toBeNull()
  return match![1]!
}

describe('report page CSP', () => {
  it('applies to the report page in both languages only', () => {
    expect(isReportRoute('/r')).toBe(true)
    expect(isReportRoute('/r/')).toBe(true)
    expect(isReportRoute('/en/r')).toBe(true)
    expect(isReportRoute('/en/r/')).toBe(true)
    expect(isReportRoute('/')).toBe(false)
    expect(isReportRoute('/versoes')).toBe(false)
    expect(isReportRoute('/r/_payload.json')).toBe(false)
  })

  it('puts the policy at the top of <head>, before any script', () => {
    const html = withReportCsp(page)
    const meta = html.indexOf('http-equiv="Content-Security-Policy"')
    expect(meta).toBeGreaterThan(html.indexOf('<head>'))
    expect(meta).toBeLessThan(html.indexOf('<script'))
  })

  it('allows only own files and the exact inline scripts of the page', () => {
    const csp = policy(withReportCsp(page))
    expect(csp).toContain('default-src \'none\'')
    expect(csp).toContain(`script-src 'self' ${sha('window.__NUXT__={};window.__NUXT__.config={a:1}')} ${sha('console.log(1)')}`)
    expect(csp).not.toMatch(/script-src[^;]*'unsafe-(inline|eval)'/)
    expect(csp).toContain('connect-src \'self\'')
    expect(csp).toContain('img-src \'self\' data:')
    expect(csp).toContain('font-src \'self\'')
    expect(csp).toContain('base-uri \'none\'')
    expect(csp).toContain('form-action \'none\'')
    expect(csp).toContain('object-src \'none\'')
    expect(csp).not.toMatch(/https?:/)
  })

  it('does not hash data blocks, which never run', () => {
    const csp = policy(withReportCsp(page))
    expect(csp).not.toContain(sha('[1,2]'))
    expect(csp).not.toContain(sha('{"@type":"WebPage"}'))
  })

  it('applies once, even if the hook runs twice', () => {
    const once = withReportCsp(page)
    expect(withReportCsp(once)).toBe(once)
    expect(once.split(REPORT_CSP_MARKER)).toHaveLength(2)
  })
})
