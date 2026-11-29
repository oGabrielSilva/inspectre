// Reads the GitHub Releases once per build and exposes them to the app as `import { releases } from '#releases'`.
import { addTemplate, addTypeTemplate, defineNuxtModule, useLogger } from 'nuxt/kit'
import { fetchReleases } from '../shared/utils/releases'

export default defineNuxtModule({
  meta: { name: 'github-releases' },
  async setup(_options, nuxt) {
    const logger = useLogger('github-releases')
    // Tests never call GitHub: they pass their own release lists to the components. `nuxt prepare` and
    // `nuxt typecheck` only need the types, so they skip the request too and spare the anonymous rate limit
    // (60 requests per hour).
    const offline = nuxt.options.test || nuxt.options._prepare
    const releases = offline ? [] : await fetchReleases(fetch, process.env.GITHUB_TOKEN)
    if (offline) {
      logger.info('Test or prepare run: no release is read.')
    }
    else if (releases.length === 0) {
      logger.warn('No published release found (no network or rate limit): the download points at the releases page.')
    }
    else {
      logger.info(`${releases.length} release(s), newest ${releases[0]!.tag}.`)
    }

    const template = addTemplate({
      filename: 'releases.mjs',
      getContents: () => `export const releases = ${JSON.stringify(releases)}\n`,
      write: true,
    })
    nuxt.options.alias['#releases'] = template.dst

    addTypeTemplate({
      filename: 'types/releases.d.ts',
      getContents: () => `declare module '#releases' {\n  export const releases: import('${nuxt.options.rootDir.replace(/\\/g, '/')}/shared/utils/releases').Release[]\n}\n`,
    }, { nuxt: true, nitro: true })
  },
})
