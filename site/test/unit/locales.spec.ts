import { describe, expect, it } from 'vitest'
import { message, siteMessages } from '../support/locales'
import { dottedKeys, localeKeys, localeValues } from '~~/shared/utils/locale-keys'

const languages = ['pt-BR', 'en'] as const

/** The instruction CPUID stays allowed; the program name and its company do not. */
const OTHER_PROGRAM = /cpu-?z|cpuid\s+inc|reimplementa|inspired by|inspirado/i

describe('site texts', () => {
  it('exist in English for every Portuguese key, and the other way round', () => {
    const [portuguese, english] = languages.map(code => localeKeys(siteMessages(code)).sort())
    expect(english).toEqual(portuguese)
  })

  it.each(languages)('%s has no key with a dot inside', (code) => {
    expect(dottedKeys(siteMessages(code))).toEqual([])
  })

  it.each(languages)('%s shows no e-mail address', (code) => {
    expect(localeValues(siteMessages(code)).filter(text => /\S+@\S+\.\S+/.test(text))).toEqual([])
  })

  it.each(languages)('%s uses no arrow or bullet character as an icon (icons are Material Symbols)', (code) => {
    expect(localeValues(siteMessages(code)).filter(text => /[←-⇿➔-➿•▶►]/.test(text))).toEqual([])
  })

  it.each(languages)('%s tells how to install the PawnIO driver with the exact winget command', (code) => {
    expect(localeValues(siteMessages(code)).some(text => text.includes('winget install --id namazso.PawnIO --exact'))).toBe(true)
  })

  it.each(languages)('%s says the app only asks GitHub for a new version, once a day, and that it can be turned off', (code) => {
    const texts = localeValues(siteMessages(code))
    expect(texts.filter(text => /google fonts|iconify/i.test(text))).toEqual([])
    const privacy = message(code, 'faq.items.privacy.a') ?? ''
    expect(privacy).toMatch(/GitHub/)
    expect(privacy).toMatch(code === 'en' ? /once a day/ : /uma vez por dia/)
    expect(privacy).toMatch(code === 'en' ? /turn [a-z ]*off/ : /desligar/)
    expect(privacy).not.toMatch(code === 'en' ? /downloads nothing|no network request/ : /não baixa nada/)
  })

  it.each(languages)('%s keeps internal paths and build terms out of the copy', (code) => {
    expect(localeValues(siteMessages(code)).filter(text => /docs\/|src\/|\.md\b|buildReport|IDENTIFIER_KEYS|pnpm|vitest/i.test(text))).toEqual([])
  })

  it.each(languages)('%s presents Inspectre on its own, without naming or comparing to another program', (code) => {
    expect(localeValues(siteMessages(code)).filter(text => OTHER_PROGRAM.test(text))).toEqual([])
  })
})
