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

  it('fills up to the limit from the first sections when there are few of them', () => {
    expect(highlights('### Adicionado\n\n- a1\n- a2\n- a3\n\n### Alterado\n\n- b1', 4)).toEqual([
      { section: 'Adicionado', text: 'a1' },
      { section: 'Alterado', text: 'b1' },
      { section: 'Adicionado', text: 'a2' },
      { section: 'Adicionado', text: 'a3' },
    ])
  })

  it('keeps only the first sentence of each item, so details and file paths stay on the releases page', () => {
    expect(highlights('- Relatório exportável em TXT. O formato está em `docs/x.md`.\n- Versão 1.2 em MT/s.', 4)).toEqual([
      { section: null, text: 'Relatório exportável em TXT.' },
      { section: null, text: 'Versão 1.2 em MT/s.' },
    ])
  })

  it('prefers items without inline code, which are the ones written for people who use the app', () => {
    expect(highlights('### A\n\n- Pelo comando `os_info`.\n- Histórico do bench.\n\n### B\n\n- Traz `benchVersion`.\n- Velocidade em MT/s.', 2)).toEqual([
      { section: 'A', text: 'Histórico do bench.' },
      { section: 'B', text: 'Velocidade em MT/s.' },
    ])
  })

  it('falls back to items with code when there are not enough plain ones', () => {
    expect(highlights('- Usa `x`.\n- Normal.', 2)).toEqual([
      { section: null, text: 'Normal.' },
      { section: null, text: 'Usa `x`.' },
    ])
  })

  it('works with notes without headings', () => {
    expect(highlights('- x\n- y', 4)).toEqual([{ section: null, text: 'x' }, { section: null, text: 'y' }])
  })
})
