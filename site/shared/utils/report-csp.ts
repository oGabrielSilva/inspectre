// Content Security Policy of the share-link page (/r/, /en/r/).
//
// GitHub Pages sends no custom headers, so the policy goes in a <meta> tag, added to the prerendered HTML by a Nitro
// hook (nuxt.config). Nuxt writes a few inline scripts (runtime config, colour mode); instead of 'unsafe-inline', each
// one is allowed by its exact SHA-256, computed from the generated HTML. The page loads nothing from another origin.
import { createHash } from 'node:crypto'

/** Present once in a page that already has the policy; makes the hook idempotent. */
export const REPORT_CSP_MARKER = 'data-report-csp'

/** The report page in Portuguese and English (with or without the trailing slash); not its payload files. */
export function isReportRoute(route: string): boolean {
  return /^(?:\/en)?\/r\/?$/.test(route)
}

const INLINE_SCRIPT = /<script(?![^>]*\ssrc=)([^>]*)>([\s\S]*?)<\/script>/g
const DATA_BLOCK = /\stype=["']?application\/(?:ld\+)?json/i

function sha256(code: string): string {
  return `'sha256-${createHash('sha256').update(code, 'utf8').digest('base64')}'`
}

export function reportCsp(html: string): string {
  const hashes = [...html.matchAll(INLINE_SCRIPT)]
    .filter(([, attributes]) => !DATA_BLOCK.test(attributes ?? ''))
    .map(([, , code]) => sha256(code ?? ''))
  return [
    'default-src \'none\'',
    ['script-src \'self\'', ...new Set(hashes)].join(' '),
    // Nuxt UI and the colour mode set styles inline; styles cannot run code.
    'style-src \'self\' \'unsafe-inline\'',
    'img-src \'self\' data:',
    'font-src \'self\'',
    // Only this site: Nuxt may read its own payload file. Nothing ever goes to another origin.
    'connect-src \'self\'',
    'manifest-src \'self\'',
    'base-uri \'none\'',
    'form-action \'none\'',
    'object-src \'none\'',
  ].join('; ')
}

/** Adds the policy right after <head>, before any script. Running it again changes nothing. */
export function withReportCsp(html: string): string {
  if (html.includes(REPORT_CSP_MARKER)) return html
  const meta = `<meta http-equiv="Content-Security-Policy" content="${reportCsp(html)}" ${REPORT_CSP_MARKER}>`
  return html.replace(/<head(\s[^>]*)?>/i, head => `${head}${meta}`)
}
