// /llms.txt: a plain, factual summary for AI assistants and answer engines (https://llmstxt.org).
import { absoluteUrl } from './seo'
import { RELEASES_PAGE, REPO_URL, SITE_URL } from './site'

/** @param download Direct Windows installer link, or the releases page when no release was read at build time. */
export function llmsTxt(download: string, version: string | null): string {
  return `# Inspectre

> Inspectre is a free, open-source (MIT) hardware inspector for Windows and Linux, built with Tauri 2, Rust and Vue 3 by Gabriel Silva as a study project. It reads the CPU, motherboard, chipset, memory and graphics card directly from the operating system (CPUID, WMI, DXGI, SMBIOS and SetupAPI on Windows; procfs and sysfs on Linux), without simulated data, has a comparable CPU benchmark and exports a report.

${version ? `Latest version: ${version}.` : 'See the releases page for the latest version.'}

## Facts

- CPU: name, vendor, codename, socket, process node, family/model/stepping, physical and logical cores with P/E labels on hybrid CPUs, caches, the full instruction set list (AVX-512 by subset, AMX, VNNI and more), and the live effective clock and load of each core.
- Motherboard: manufacturer, model, chipset, BIOS version and date, SMBIOS, UEFI or legacy BIOS, Secure Boot, TPM presence and version (read without administrator rights).
- Memory: total, slots, module per slot (type, speed in MT/s, rank, voltages, manufacturer, part number), channel configuration, live usage. On Linux, modules come from the SPD through the ee1004 and spd5118 drivers when available.
- Graphics: adapters with dedicated and shared memory, driver, resolution, refresh rate, integrated or dedicated, current and maximum PCIe link and temperature when reported; on NVIDIA cards on Windows, clocks, load, power and VBIOS through NVML.
- Benchmark: SHA-256, AES-256 and a prime sieve, single and multi-thread, with a local history and a comparison between two runs or against a shared report.
- Report: export as TXT, HTML or JSON, or a share link that carries the report after the "#". Serial numbers and identifiers are hidden by default. Nothing is sent anywhere until the user copies and sends the file or the link. Whoever gets a link opens it in any browser on this site, where the report is decoded locally and marked as self-reported; the app also reads a pasted link in its Bench tab.
- Advanced mode (optional, off by default, Windows x64): uses the PawnIO kernel driver that the user installs (winget install --id namazso.PawnIO --exact) and runs the app as administrator. Read-only: CPU package temperature, TjMax, voltage (VID, except on Zen 4 and 5) and real BCLK; memory timings in use on AMD Zen; SPD type, density and JEDEC timings per slot. XMP/EXPO profiles, SPD manufacturer and part number are not read, and Intel memory timings are not supported yet.
- Without advanced mode, CPU temperature on Windows usually shows N/A. On Linux it comes from hwmon without root.
- Platforms: Windows 10 and 11 on x64 and ARM64 (.exe or .msi installer) and Linux x64 (.deb, .rpm, AppImage). No macOS version.
- Nothing is code-signed: Windows SmartScreen warns on first run.
- No account, no telemetry. Fonts and icons are bundled. The only request the app makes on its own: it asks GitHub once a day whether a new version exists, sending no data, and only links to the release page (nothing is downloaded or installed). The user can turn this check off.
- Interface in Brazilian Portuguese and English.
- Licence: MIT.

## Links

- [Website (Portuguese)](${SITE_URL})
- [Website (English)](${absoluteUrl('/en')})
- [Download for Windows x64](${download})
- [All releases and installers](${RELEASES_PAGE})
- [Source code](${REPO_URL})
- [Changelog](${REPO_URL}/blob/main/CHANGELOG.md)
`
}
