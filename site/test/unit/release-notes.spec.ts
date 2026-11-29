import { describe, expect, it } from 'vitest'
import { highlights, inlineParts, noteBlocks } from '~/utils/release-notes'

describe('noteBlocks', () => {
  it('reads headings, bullet lists and paragraphs', () => {
    expect(noteBlocks('### Corrigido\n\n- um\n- dois\n\nTexto\ncontinua')).toEqual([
      { kind: 'heading', text: 'Corrigido' },
      { kind: 'list', items: ['um', 'dois'] },
      { kind: 'paragraph', text: 'Texto continua' },
    ])
  })

  it('handles Windows line endings and drops bold markers', () => {
    expect(noteBlocks('- **forte** e normal\r\n- outro')).toEqual([{ kind: 'list', items: ['forte e normal', 'outro'] }])
  })
})

describe('inlineParts', () => {
  it('turns http(s) links and inline code into parts, and leaves HTML as text', () => {
    expect(inlineParts('Veja [notas](https://example.test) e `save_capture` <b>x</b>')).toEqual([
      { text: 'Veja ' },
      { text: 'notas', href: 'https://example.test' },
      { text: ' e ' },
      { text: 'save_capture', code: true },
      { text: ' <b>x</b>' },
    ])
  })

  it('never makes a link from a non-http scheme', () => {
    expect(inlineParts('[x](javascript:alert(1))').every(part => !part.href)).toBe(true)
  })
})

describe('highlights', () => {
  const notes = '### Segurança\n\n- a1\n- a2\n\n### Corrigido\n\n- b1\n- b2\n\n### Alterado\n\n- c1\n\n### Infra\n\n- d1\n\n### Extra\n\n- e1'

  it('takes the first item of each section, up to the limit', () => {
    expect(highlights(notes, 4)).toEqual([
      { section: 'Segurança', text: 'a1' },
      { section: 'Corrigido', text: 'b1' },
      { section: 'Alterado', text: 'c1' },
      { section: 'Infra', text: 'd1' },
    ])
  })

  it('works with notes without headings', () => {
    expect(highlights('- x\n- y', 4)).toEqual([{ section: null, text: 'x' }, { section: null, text: 'y' }])
  })
})
