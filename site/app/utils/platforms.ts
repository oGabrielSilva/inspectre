// Display data of each platform: i18n key and icon. Shared by the download section and the releases page.
import type { PlatformId } from '~~/shared/utils/releases'

export const PLATFORMS: { id: PlatformId, key: string, icon: string }[] = [
  { id: 'windows-x64', key: 'windowsX64', icon: 'i-material-symbols-desktop-windows-outline-rounded' },
  { id: 'windows-arm64', key: 'windowsArm64', icon: 'i-material-symbols-laptop-windows-outline-rounded' },
  { id: 'linux', key: 'linux', icon: 'i-material-symbols-terminal-rounded' },
]

export function platformOf(id: PlatformId) {
  return PLATFORMS.find(platform => platform.id === id)!
}
