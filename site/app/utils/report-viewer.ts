// The share-link page reads links with the desktop app's own code (one decoder, one validator, one set of limits),
// imported from the app at the repository root. Those modules use relative imports only, so they build here too.
// Labels of the report rows also come from the app's translations: the page and the app always name a field the same.
import appBenchEn from '../../../src/i18n/locales/en/bench.json'
import appShareEn from '../../../src/i18n/locales/en/share.json'
import appBenchPt from '../../../src/i18n/locales/pt-BR/bench.json'
import appSharePt from '../../../src/i18n/locales/pt-BR/share.json'
import type { Translate } from '../../../src/shared/share/view'

export { MAX_JSON_BYTES, MAX_PAYLOAD_CHARS } from '../../../src/shared/share/codec'
export { describeReport, openReportLink } from '../../../src/shared/share/view'
export type { OpenResult, ViewSection } from '../../../src/shared/share/view'
export type { SharedView } from '../../../src/shared/share/share'

type Messages = { [key: string]: string | Messages }

const APP_MESSAGES: Record<string, Messages> = {
  'pt-BR': { share: appSharePt, bench: appBenchPt },
  'en': { share: appShareEn, bench: appBenchEn },
}

/** `t` for the app's keys (`share.fields.name`, `bench.workloads.sha256`); an unknown key comes back as is. */
export function reportTranslator(locale: string): Translate {
  const messages = APP_MESSAGES[locale] ?? APP_MESSAGES['pt-BR']!
  return (key, params) => {
    const found = key.split('.').reduce<string | Messages | undefined>(
      (node, part) => (node && typeof node === 'object' ? node[part] : undefined),
      messages,
    )
    if (typeof found !== 'string') return key
    return found.replace(/\{(\w+)\}/g, (match, name: string) => (params && name in params ? String(params[name]) : match))
  }
}
