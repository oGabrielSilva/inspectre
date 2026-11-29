import { describe, expect, it, vi } from 'vitest'
import raw from '../fixtures/github-releases.json'
import { fetchReleases, latestStable, mapInstallers, mapReleases, primaryDownload } from '~~/shared/utils/releases'

describe('mapReleases', () => {
  const releases = mapReleases(raw)

  it('leaves drafts out and sorts newest first', () => {
    expect(releases.map(r => r.tag)).toEqual(['v0.3.0-beta.1', 'v0.2.0', 'v0.1.0'])
  })

  it('maps the seven installers tauri-action attaches, in display order', () => {
    const v020 = releases.find(r => r.tag === 'v0.2.0')!
    expect(v020.installers.map(i => `${i.platform} ${i.kind}`)).toEqual([
      'windows-x64 exe',
      'windows-x64 msi',
      'windows-arm64 exe',
      'windows-arm64 msi',
      'linux deb',
      'linux rpm',
      'linux appimage',
    ])
  })

  it('keeps the SHA-256 GitHub computes for each file, without the prefix', () => {
    const exe = releases.find(r => r.tag === 'v0.2.0')!.installers[0]!
    expect(exe.sha256).toBe('3ddd5221bc84ebc021058f0faf04c6ef9683919cd48afb752108dfac6c592fee')
    expect(releases.find(r => r.prerelease)!.installers[0]!.sha256).toBeNull()
  })

  it('keeps the release notes as written', () => {
    expect(releases.find(r => r.tag === 'v0.2.0')!.notes).toContain('### Segurança')
  })

  it('ignores files that are not installers', () => {
    expect(mapInstallers([{ name: 'Inspectre_0.2.0_x64-setup.exe.sig', size: 1, digest: null, browser_download_url: 'x' }])).toEqual([])
  })
})

describe('latestStable', () => {
  it('skips prereleases', () => {
    expect(latestStable(mapReleases(raw))?.version).toBe('0.2.0')
  })

  it('is null without releases', () => {
    expect(latestStable([])).toBeNull()
  })
})

describe('primaryDownload', () => {
  it('is the Windows x64 .exe of the latest stable release', () => {
    expect(primaryDownload(latestStable(mapReleases(raw)))).toBe('https://github.com/oGabrielSilva/inspectre/releases/download/v0.2.0/Inspectre_0.2.0_x64-setup.exe')
  })

  it('falls back to the releases page', () => {
    expect(primaryDownload(null)).toBe('https://github.com/oGabrielSilva/inspectre/releases')
  })
})

describe('fetchReleases', () => {
  it('reads the public releases of oGabrielSilva/inspectre with the token', async () => {
    const fetcher = vi.fn().mockResolvedValue(new Response(JSON.stringify(raw)))
    const releases = await fetchReleases(fetcher, 'token')
    expect(fetcher.mock.calls[0]![0]).toBe('https://api.github.com/repos/oGabrielSilva/inspectre/releases?per_page=30')
    expect(fetcher.mock.calls[0]![1].headers.Authorization).toBe('Bearer token')
    expect(releases).toHaveLength(3)
  })

  it('never fails the build: an error or a rate limit give an empty list', async () => {
    expect(await fetchReleases(vi.fn().mockRejectedValue(new Error('offline')))).toEqual([])
    expect(await fetchReleases(vi.fn().mockResolvedValue(new Response('{}', { status: 403 })))).toEqual([])
  })
})
