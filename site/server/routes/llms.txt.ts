import { releases } from '#releases'
import { llmsTxt } from '../../shared/utils/llms'
import { latestStable, primaryDownload } from '../../shared/utils/releases'

// Prerendered into a static llms.txt with the download link of this build.
export default defineEventHandler((event) => {
  setHeader(event, 'Content-Type', 'text/plain; charset=utf-8')
  const release = latestStable(releases)
  return llmsTxt(primaryDownload(release), release?.version ?? null)
})
