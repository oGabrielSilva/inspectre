import { describe, expect, it } from 'vitest'
import { siteMessages } from '../support/locales'
import { dottedKeys, localeKeys, localeValues } from '~~/shared/utils/locale-keys'

const languages = ['pt-BR', 'en'] as const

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

  it.each(languages)('%s keeps the CPU-Z trademark note', (code) => {
    expect(siteMessages(code).footer).toMatchObject({ trademark: expect.stringContaining('CPUID Inc.') })
  })
})
