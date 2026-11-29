// Real captures of the Inspectre app shown on the page (public/screens), made as described in screenshots/README.md.

export type ScreenId = 'cpu' | 'mainboard'

export interface Screen {
  id: ScreenId
  /** Size of the largest image, for width/height attributes (no layout shift). */
  width: number
  height: number
  /** Generated widths, largest first; the smaller one serves narrow screens. */
  widths: [number, number]
}

export const SCREENS: Screen[] = [
  // The whole window on the CPU tab.
  { id: 'cpu', width: 1600, height: 840, widths: [1600, 800] },
  // Only the Motherboard and BIOS cards, with the serial number covered.
  { id: 'mainboard', width: 800, height: 500, widths: [800, 400] },
]

export function screen(id: ScreenId): Screen {
  return SCREENS.find(s => s.id === id)!
}

/** Site path of a screenshot at one of its generated widths. */
export function screenSrc(id: ScreenId, width: number): string {
  return `/screens/${id}-${width}.webp`
}
