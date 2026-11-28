// /llms.txt: a plain, factual summary for AI assistants and answer engines (https://llmstxt.org).
import { absoluteUrl } from './seo'
import { RELEASES_PAGE, REPO_URL, SITE_URL } from './site'

/** @param download Direct Windows installer link, or the releases page when no release was read at build time. */
export function llmsTxt(download: string, version: string | null): string {
  return `# Inspectre

> Inspectre is a free, open-source (MIT) system information tool for Windows 11, inspired by CPU-Z, built with Tauri 2, Rust and Vue 3 by Gabriel Silva as a study project. It reads the CPU, motherboard, memory and graphics card directly from Windows (CPUID, WMI, DXGI), without simulated data, and includes a small CPU benchmark.

Inspectre is an independent project with no affiliation to CPUID Inc., which owns the CPU-Z trademark.${version ? ` Latest version: ${version}.` : ''}

## Facts

- CPU: name, vendor, codename, socket, family/model/stepping, physical and logical cores, L1/L2/L3 caches, instruction sets (CPUID), clock and per-core usage updated live.
- Motherboard: manufacturer, model, BIOS version and date, UEFI or legacy BIOS, Secure Boot, TPM presence and version (read without administrator rights).
- Memory: total, slots, module per slot (type, speed, manufacturer, part number), channel configuration, live usage.
- Graphics: adapters through DXGI, dedicated and shared memory, driver version and date, current resolution and refresh rate, integrated or dedicated.
- Benchmark: SHA-256, AES-256 and a prime sieve, single and multi-thread, with the scaling factor.
- Screen capture of the app window, saved where the user chooses.
- Runs in user mode, with no kernel driver. Because of that, CPU temperature and voltages usually show N/A, and memory timings and SPD data are not read.
- Platforms: Windows 11 x64 and ARM64 (installer .exe or .msi). Linux builds (.deb, .rpm, .AppImage) open, but Linux-specific hardware probes are not implemented yet.
- The installers are not code-signed: Windows SmartScreen warns on first run.
- No account, no telemetry. The interface currently loads its fonts and icons from Google Fonts and Iconify.
- Interface in Portuguese (pt-BR).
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
