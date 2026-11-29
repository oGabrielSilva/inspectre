// Release notes are markdown written on GitHub (here, the CHANGELOG section of each version). The site shows them
// without a markdown library and without v-html: headings, bullet lists and paragraphs as text, plus http(s) links
// and inline code. Anything else, HTML included, stays literal text and Vue escapes it.

export type NoteBlock
  = | { kind: 'heading', text: string }
    | { kind: 'list', items: string[] }
    | { kind: 'paragraph', text: string }

/** Drops emphasis markers (`**bold**`, `__x__`), which would otherwise show as literal characters. */
const plain = (line: string) => line.replace(/\*\*(.+?)\*\*/g, '$1').replace(/__(.+?)__/g, '$1').trim()

/** Blocks of one stretch of text between blank lines. */
function blocksOf(part: string): NoteBlock[] {
  const blocks: NoteBlock[] = []
  for (const line of part.split('\n')) {
    const heading = /^#{1,6}\s+(.*)$/.exec(line)
    const item = /^\s*[*-]\s+(.*)$/.exec(line)
    const last = blocks.at(-1)
    if (heading) {
      blocks.push({ kind: 'heading', text: plain(heading[1]!) })
    }
    else if (item && last?.kind === 'list') {
      last.items.push(plain(item[1]!))
    }
    else if (item) {
      blocks.push({ kind: 'list', items: [plain(item[1]!)] })
    }
    else if (line.trim() !== '' && last?.kind === 'paragraph') {
      last.text = `${last.text} ${plain(line)}`
    }
    else if (line.trim() !== '') {
      blocks.push({ kind: 'paragraph', text: plain(line) })
    }
  }
  return blocks
}

export function noteBlocks(markdown: string): NoteBlock[] {
  return markdown.replace(/\r\n/g, '\n').split(/\n\s*\n/).flatMap(blocksOf)
}

export interface InlinePart {
  text: string
  /** Only http(s) URLs become links. */
  href?: string
  /** Inline code (`name`), shown in the monospace font. */
  code?: boolean
}

const INLINE = /`([^`]+)`|\[([^\]]+)\]\((https?:\/\/[^\s)]+)\)|(https?:\/\/[^\s)]+)/g

export function inlineParts(text: string): InlinePart[] {
  const parts: InlinePart[] = []
  let cursor = 0
  for (const match of text.matchAll(INLINE)) {
    if (match.index > cursor) {
      parts.push({ text: text.slice(cursor, match.index) })
    }
    if (match[1]) {
      parts.push({ text: match[1], code: true })
    }
    else if (match[2]) {
      parts.push({ text: match[2], href: match[3] })
    }
    else {
      parts.push({ text: match[4]!, href: match[4] })
    }
    cursor = match.index + match[0].length
  }
  if (cursor < text.length) {
    parts.push({ text: text.slice(cursor) })
  }
  return parts
}

export interface Highlight {
  /** The heading the item sits under (`Corrigido`), or null when the notes have no headings. */
  section: string | null
  text: string
}

/** The first sentence of a note item: the details (and any file paths) stay on the releases page. */
export function firstSentence(text: string): string {
  return text.split(/(?<=[.!?])\s+(?=[A-ZÀ-Ý])/)[0]!.trim()
}

/** One item per section per round (first of each, then second of each...), until `max`. */
function roundRobin(sections: { section: string | null, items: string[] }[], max: number): Highlight[] {
  const picked: Highlight[] = []
  const longest = Math.max(0, ...sections.map(s => s.items.length))
  for (let round = 0; round < longest && picked.length < max; round++) {
    for (const { section, items } of sections) {
      const item = items[round]
      if (item !== undefined && picked.length < max) {
        picked.push({ section, text: item })
      }
    }
  }
  return picked
}

/**
 * A short "what's new": the first item of each section, then the second of each, and so on, up to `max`, each cut
 * to its first sentence. Items without inline code come first: they are the ones written for people who use the app,
 * while `os_info` or `benchVersion` are details for developers. Notes without sections give their first items.
 */
export function highlights(markdown: string, max: number): Highlight[] {
  const sections: { section: string | null, items: string[] }[] = []
  let current: { section: string | null, items: string[] } | undefined
  for (const block of noteBlocks(markdown)) {
    if (block.kind === 'heading') {
      current = { section: block.text, items: [] }
      sections.push(current)
    }
    else if (block.kind === 'list') {
      if (!current) {
        current = { section: null, items: [] }
        sections.push(current)
      }
      current.items.push(...block.items)
    }
  }

  const sentences = sections.map(({ section, items }) => ({ section, items: items.map(firstSentence) }))
  const hasCode = (text: string) => text.includes('`')
  const plain = roundRobin(sentences.map(s => ({ ...s, items: s.items.filter(text => !hasCode(text)) })), max)
  const technical = roundRobin(sentences.map(s => ({ ...s, items: s.items.filter(hasCode) })), max - plain.length)
  return [...plain, ...technical]
}
