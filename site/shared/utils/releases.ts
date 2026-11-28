// The latest release of Inspectre, read from the GitHub Releases at build time, with one installer per platform.
import { REPO, RELEASES_PAGE } from './site'

export type PlatformId = 'windows-x64' | 'windows-arm64' | 'linux'

export type InstallerKind = 'exe' | 'msi' | 'deb' | 'rpm' | 'appimage'

export interface Installer {
  platform: PlatformId
  kind: InstallerKind
  name: string
  url: string
  size: number
  /** SHA-256 GitHub computed for the uploaded file (hex), or null for files uploaded before it did. */
  sha256: string | null
}

export interface Release {
  /** Without the leading "v": `0.2.0`. */
  version: string
  tag: string
  /** ISO 8601. */
  publishedAt: string
  prerelease: boolean
  htmlUrl: string
  /** Release notes in GitHub-flavoured markdown, as written (untrusted text: never rendered as HTML). */
  notes: string
  installers: Installer[]
}

/**
 * File names that tauri-action attaches (release.yml), e.g. `Inspectre_0.2.0_x64-setup.exe`,
 * `Inspectre-0.2.0-1.x86_64.rpm`. Order = order shown on the page.
 */
const PATTERNS: { platform: PlatformId, kind: InstallerKind, pattern: RegExp }[] = [
  { platform: 'windows-x64', kind: 'exe', pattern: /_x64-setup\.exe$/i },
  { platform: 'windows-x64', kind: 'msi', pattern: /_x64\.msi$/i },
  { platform: 'windows-arm64', kind: 'exe', pattern: /_arm64-setup\.exe$/i },
  { platform: 'windows-arm64', kind: 'msi', pattern: /_arm64\.msi$/i },
  { platform: 'linux', kind: 'deb', pattern: /_amd64\.deb$/i },
  { platform: 'linux', kind: 'rpm', pattern: /\.x86_64\.rpm$/i },
  { platform: 'linux', kind: 'appimage', pattern: /_amd64\.AppImage$/i },
]

interface GitHubAsset {
  name: string
  size: number
  /** `sha256:<hex>`, filled by GitHub for every uploaded asset. */
  digest?: string | null
  browser_download_url: string
}

interface GitHubRelease {
  tag_name: string
  draft: boolean
  prerelease: boolean
  published_at: string
  html_url: string
  body?: string | null
  assets?: GitHubAsset[]
}

function isPublishedRelease(value: unknown): value is GitHubRelease {
  const release = value as Partial<GitHubRelease> | null
  return typeof release === 'object' && release !== null
    && typeof release.tag_name === 'string' && typeof release.published_at === 'string' && release.draft !== true
}

/** Known installers of one release, in display order; unknown files (signatures, checksums) are left out. */
export function mapInstallers(assets: GitHubAsset[]): Installer[] {
  return PATTERNS.flatMap(({ platform, kind, pattern }) => {
    const asset = assets.find(a => pattern.test(a.name))
    if (!asset) {
      return []
    }
    const sha256 = /^sha256:([0-9a-f]{64})$/i.exec(asset.digest ?? '')?.[1]?.toLowerCase() ?? null
    return [{ platform, kind, name: asset.name, url: asset.browser_download_url, size: asset.size, sha256 }]
  })
}

/** Published releases (drafts left out), newest first. Anything that is not a release object is ignored. */
export function mapReleases(raw: unknown[]): Release[] {
  return raw.filter(isPublishedRelease)
    .map(release => ({
      version: release.tag_name.replace(/^v/, ''),
      tag: release.tag_name,
      publishedAt: release.published_at,
      prerelease: release.prerelease === true,
      htmlUrl: release.html_url,
      notes: release.body ?? '',
      installers: mapInstallers(release.assets ?? []),
    }))
    .sort((a, b) => b.publishedAt.localeCompare(a.publishedAt))
}

/** The release the page offers: the newest one that is not a prerelease and has at least one installer. */
export function latestStable(releases: Release[]): Release | null {
  return releases.find(release => !release.prerelease && release.installers.length > 0) ?? null
}

/** The main download: the Windows x64 installer of the latest stable release, or the releases page. */
export function primaryDownload(release: Release | null): string {
  return release?.installers.find(i => i.platform === 'windows-x64' && i.kind === 'exe')?.url ?? RELEASES_PAGE
}

/** Longest wait for each GitHub request: a hanging network must not stall the build. */
const TIMEOUT_MS = 10_000

/**
 * Reads the releases from the GitHub REST API. Never throws: no network, a timeout or the rate limit give an empty
 * list, so the site still builds and the download points at the releases page.
 */
export async function fetchReleases(fetcher: typeof fetch = fetch, token?: string): Promise<Release[]> {
  const headers: Record<string, string> = { 'Accept': 'application/vnd.github+json', 'X-GitHub-Api-Version': '2022-11-28' }
  if (token) {
    headers.Authorization = `Bearer ${token}`
  }
  try {
    const response = await fetcher(`https://api.github.com/repos/${REPO}/releases?per_page=30`, { headers, signal: AbortSignal.timeout(TIMEOUT_MS) })
    const body: unknown = response.ok ? await response.json() : undefined
    return Array.isArray(body) ? mapReleases(body) : []
  }
  catch {
    return []
  }
}
