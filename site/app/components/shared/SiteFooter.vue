<script setup lang="ts">
import { AUTHOR, REPO_URL } from '~~/shared/utils/site'

const { t } = useI18n()
const publicPath = usePublicPath()
const localePath = useLocalePath()

const links = computed(() => [
  { label: t('footer.source'), href: REPO_URL },
  { label: t('footer.changelog'), href: `${REPO_URL}/blob/main/CHANGELOG.md` },
  { label: t('footer.issues'), href: `${REPO_URL}/issues` },
  { label: t('footer.license'), href: `${REPO_URL}/blob/main/LICENSE` },
])
</script>

<template>
  <footer class="border-t border-default">
    <div class="mx-auto flex max-w-7xl flex-col gap-6 px-4 py-10 sm:px-6">
      <div class="flex flex-col gap-6 md:flex-row md:items-center md:justify-between">
        <div class="flex items-center gap-3">
          <img
            :src="publicPath('/icon.png')"
            alt=""
            width="24"
            height="24"
          >
          <a
            :href="AUTHOR.url"
            class="text-sm text-muted hover:text-highlighted"
          >{{ t('footer.madeBy') }}</a>
        </div>
        <ul class="flex flex-wrap gap-x-6 gap-y-2 text-sm">
          <li>
            <NuxtLink
              :to="localePath('releases')"
              class="text-muted hover:text-highlighted"
            >
              {{ t('nav.releases') }}
            </NuxtLink>
          </li>
          <li
            v-for="link in links"
            :key="link.href"
          >
            <a
              :href="link.href"
              class="text-muted hover:text-highlighted"
            >{{ link.label }}</a>
          </li>
        </ul>
      </div>
      <p class="text-xs text-dimmed">
        {{ t('footer.trademark') }}
      </p>
    </div>
  </footer>
</template>
