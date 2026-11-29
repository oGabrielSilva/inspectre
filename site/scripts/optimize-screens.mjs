// Converts the raw screenshots (screenshots/raw/<id>.png, 1920 × 1009 captures of the app, not versioned) into the
// WebP files the page serves (public/screens/<id>-<width>.webp) and the Open Graph image (public/og/og.png).
// The CPU capture is cropped to 1920 × 1008 so every width keeps an exact 40:21 ratio. Needs ffmpeg on the PATH
// (`winget install Gyan.FFmpeg`). Run with `pnpm screens` and commit public/.
import { execFileSync } from 'node:child_process'
import { mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const path = relative => fileURLToPath(new URL(relative, import.meta.url))
const ffmpeg = args => execFileSync('ffmpeg', ['-loglevel', 'error', '-y', ...args])

// Keep in step with SCREENS in app/utils/screens.ts (images.spec.ts checks the files against it).
// `filter` crops the capture before scaling. The motherboard image keeps only the Motherboard and BIOS cards
// (800 × 500) and covers the serial number of the board with a solid bar.
const screens = {
  cpu: { widths: [1600, 800], filter: 'crop=1920:1008:0:0' },
  mainboard: {
    widths: [800, 400],
    filter: 'crop=800:500:272:140,drawbox=x=630:y=176:w=148:h=24:color=0x2a2a2a:t=fill',
  },
}

mkdirSync(path('../public/screens'), { recursive: true })
mkdirSync(path('../public/og'), { recursive: true })
for (const [id, { widths, filter }] of Object.entries(screens)) {
  for (const width of widths) {
    ffmpeg([
      '-i', path(`../screenshots/raw/${id}.png`),
      '-filter_complex', `${filter},scale=${width}:-1:flags=lanczos`,
      '-c:v', 'libwebp', '-quality', '86', '-compression_level', '6',
      path(`../public/screens/${id}-${width}.webp`),
    ])
    console.log(`public/screens/${id}-${width}.webp`)
  }
}

// Open Graph: the CPU tab, 1200 × 630.
ffmpeg(['-i', path('../screenshots/raw/cpu.png'), '-vf', 'crop=1920:1008:0:0,scale=1200:630:flags=lanczos', path('../public/og/og.png')])
console.log('public/og/og.png')
