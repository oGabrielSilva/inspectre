import { describe, expect, it } from 'vitest'
import { detectPlatform } from '~/utils/platform'

describe('detectPlatform', () => {
  it('reads Windows x64 from the user agent', () => {
    expect(detectPlatform({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36' })).toBe('windows-x64')
  })

  it('uses the client hints architecture for Windows on ARM (the user agent still says x64)', () => {
    expect(detectPlatform({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', platform: 'Windows', architecture: 'arm' })).toBe('windows-arm64')
  })

  it('reads Linux on x86-64 and ignores Android', () => {
    expect(detectPlatform({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64)' })).toBe('linux')
    expect(detectPlatform({ userAgent: 'Mozilla/5.0 (Linux; Android 15; Pixel 9)' })).toBeNull()
  })

  it('has no installer to recommend for macOS or phones', () => {
    expect(detectPlatform({ userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 15_0)' })).toBeNull()
    expect(detectPlatform({ userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)' })).toBeNull()
  })
})
