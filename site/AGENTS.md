# Inspectre site

Public landing page of Inspectre: Nuxt 4 + Nuxt UI v4, rendered to static HTML by `nuxt generate` (SSR at build time, no server) and published on GitHub Pages at `https://ogabrielsilva.github.io/inspectre/` by `.github/workflows/pages.yml`. Portuguese (`pt-BR`) at `/`, English under `/en/`. It is a separate project from the desktop app at the repository root (own `package.json`, pnpm, own ESLint); the root lint and Prettier ignore `site/`.

The UI rules follow the Caixa-Preta landing page (square corners, Nuxt UI, Material Symbols icons and fonts bundled at build, pt-BR and en, JSON-LD, accessibility, tests). The name, icon and palette are Inspectre's own: the teal of the app icon on neutral greys, the same colours the desktop app uses.

## Structure

| Path | Responsibility |
|---|---|
| `app/pages/` | `index.vue` (home), `releases.vue` (`/versoes`, `/en/releases`) and `r.vue` (`/r`, `/en/r`: opens a share link from the app in the browser; `noindex`, out of the sitemap, strict CSP): composition, SEO and JSON-LD. |
| `app/components/home/` | One component per section: hero, uses, features, screenshots, limits, download, FAQ. |
| `app/components/changelog/` | Release list, release notes (markdown read as text, never v-html) and inline text with code and links. |
| `app/components/shared/` | Header, footer, `FileList` (every installer with size, SHA-256 and direct download), `KeepHyphens`. |
| `app/composables/` | `usePageSeo` (title, description, Open Graph, canonical, hreflang), `usePublicPath`. |
| `app/utils/` | `faq.ts` (questions, also the FAQPage JSON-LD), `screens.ts` (screenshots), `release-notes.ts` (notes parser and "what's new"), `platform.ts` (the visitor's system, for the recommended installer), `platforms.ts` (labels and icons), `report-viewer.ts` (the share-link decoder, validator and row labels, imported from the desktop app in `../src`, never copied). |
| `shared/utils/` | Pure functions: `site.ts` (URLs, repository, author), `releases.ts` (GitHub Releases and installers per platform), `seo.ts` (absolute URLs, JSON-LD, sitemap, robots), `llms.ts`, `locale-keys.ts`, `report-csp.ts` (the share-link page's Content-Security-Policy, added to its HTML at prerender). |
| `modules/github-releases.ts` | Reads the GitHub Releases once at build time and exposes them as `#releases`. A failed request never fails the build: the download points at the releases page. |
| `server/routes/` | `sitemap.xml`, `robots.txt`, `llms.txt`, prerendered into static files. |
| `public/` | App icon, favicon, screenshots (`screens/`), Open Graph image (`og/og.png`). |
| `screenshots/` | How the screenshots are made (`README.md`); raw captures go in `raw/` (not versioned). |

## Rules

- User-facing text always comes from `i18n/locales/*.json`. Both files have the same keys, no key contains a dot, no text contains an e-mail address, and no arrow or bullet character stands in for an icon (tests enforce all four). Icons are Material Symbols.
- Absolute URLs only through `absoluteUrl()` (`shared/utils/seo.ts`): the project path `/inspectre/` appears exactly once.
- The visible FAQ and the `FAQPage` JSON-LD come from the same list (`app/utils/faq.ts`).
- Nothing is loaded from a third party at runtime: no analytics, no font or icon CDN.
- Honest copy, in the owner's voice (first person, direct): the limits section and the FAQ say what the app does not do yet (nothing is signed, no XMP/EXPO or SPD factory data, no Intel memory timings, no macOS); update them with each release. Screenshots are real captures; the motherboard one hides the board serial number.
- The share-link page renders every value from a link as text (never `v-html`), loads nothing from another origin and carries a `<meta>` Content-Security-Policy with the exact hashes of Nuxt's inline scripts (`script-src` without `unsafe-inline` or `unsafe-eval`). The modules it imports from `../src/shared` must keep relative imports (no `@/`), or the site build breaks.
- Everything stays in the same tab: release notes and the release history are pages of this site, downloads go straight to the file, and no link uses `target="_blank"` (a test checks the home page).
- Icons named outside `.vue` files (e.g. `app/utils/platforms.ts`) must be listed in `icon.clientBundle.icons`: the scan reads components only (a test checks it).
- Inspectre is presented on its own terms, as a free, open-source hardware inspector: no other program is named or compared (the locale and llms.txt tests and the repository CI check it). The CPUID instruction of x86 is fine to mention.
- The author appears only as "Gabriel Silva" with the GitHub profile; never an e-mail address.

## Commands (Node 22.13+, pnpm)

```powershell
pnpm install
pnpm dev          # http://localhost:3000/inspectre/
pnpm lint
pnpm typecheck
pnpm test
pnpm generate     # static site into .output/public (reads the GitHub Releases)
# Locally, give it a token: the anonymous API limit is 60 requests per hour, and without releases the page falls back
# to "open the releases on GitHub". `nuxt prepare` and `nuxt typecheck` never call the API.
$env:GITHUB_TOKEN = gh auth token; pnpm generate
pnpm screens      # turn screenshots/raw/*.png into public/screens and public/og (needs ffmpeg)
```
