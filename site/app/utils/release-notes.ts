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

/**
 * A short "what's new": the first item of each section, up to `max`. Notes without sections give their first items.
 */
export function highlights(markdown: string, max: number): Highlight[] {
  const picked: Highlight[] = []
  let section: string | null = null
  let sectionTaken = false
  for (const block of noteBlocks(markdown)) {
    if (block.kind === 'heading') {
      section = block.text
      sectionTaken = false
    }
    else if (block.kind === 'list') {
      const items: string[] = section === null ? block.items : sectionTaken ? [] : block.items.slice(0, 1)
      for (const text of items) {
        picked.push({ section, text })
      }
      sectionTaken = sectionTaken || items.length > 0
    }
  }
  return picked.slice(0, max)
}
