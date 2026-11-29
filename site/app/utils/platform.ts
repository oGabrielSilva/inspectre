// Which installer to recommend to the visitor. Runs in the browser after the page loads (the static HTML recommends
// Windows x64, the most common case). Pure, so it is tested with plain user agent strings.
import type { PlatformId } from '~~/shared/utils/releases'

export interface PlatformHints {
  userAgent: string
  /** `navigator.userAgentData.platform` (Chromium only). */
  platform?: string
  /** High-entropy client hint `architecture` (`x86` or `arm`), Chromium only. */
  architecture?: string
}

/** The platform of the visitor, or null when Inspectre has no installer for it (macOS, phones, 32-bit). */
export function detectPlatform({ userAgent, platform, architecture }: PlatformHints): PlatformId | null {
  const ua = userAgent.toLowerCase()
  if (/android|iphone|ipad|cros/.test(ua)) {
    return null
  }
  if (platform === 'Windows' || ua.includes('windows nt')) {
    // Windows on ARM reports "Win64; x64" in the user agent; only the client hints tell the truth.
    return architecture === 'arm' ? 'windows-arm64' : 'windows-x64'
  }
  if (platform === 'Linux' || /linux (x86_64|amd64)/.test(ua)) {
    return 'linux'
  }
  return null
}

interface UserAgentData {
  platform: string
  getHighEntropyValues: (hints: string[]) => Promise<{ architecture?: string }>
}

/** Reads the hints of this browser. Never throws: without client hints it falls back to the user agent. */
export async function browserPlatform(): Promise<PlatformId | null> {
  const data = (navigator as Navigator & { userAgentData?: UserAgentData }).userAgentData
  let architecture: string | undefined
  try {
    architecture = (await data?.getHighEntropyValues(['architecture']))?.architecture
  }
  catch {
    architecture = undefined
  }
  return detectPlatform({ userAgent: navigator.userAgent, platform: data?.platform, architecture })
}
