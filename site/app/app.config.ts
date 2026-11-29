// Inspectre palette: the teal of the app icon on neutral greys, the same colours the desktop app uses
// (vite.config.ts of the app). Semantic colours by meaning only.
export default defineAppConfig({
  ui: {
    colors: {
      primary: 'teal',
      success: 'emerald',
      warning: 'amber',
      error: 'rose',
      neutral: 'neutral',
    },
    // Material Symbols (rounded), bundled with the page: no icon is fetched at runtime, and no text character is
    // used as an icon.
    icons: {
      arrowDown: 'i-material-symbols-arrow-downward-rounded',
      arrowLeft: 'i-material-symbols-arrow-back-rounded',
      arrowRight: 'i-material-symbols-arrow-forward-rounded',
      arrowUp: 'i-material-symbols-arrow-upward-rounded',
      caution: 'i-material-symbols-error-outline-rounded',
      check: 'i-material-symbols-check-rounded',
      chevronDown: 'i-material-symbols-keyboard-arrow-down-rounded',
      chevronLeft: 'i-material-symbols-chevron-left-rounded',
      chevronRight: 'i-material-symbols-chevron-right-rounded',
      chevronUp: 'i-material-symbols-keyboard-arrow-up-rounded',
      close: 'i-material-symbols-close-rounded',
      dark: 'i-material-symbols-dark-mode-outline-rounded',
      external: 'i-material-symbols-arrow-outward-rounded',
      info: 'i-material-symbols-info-outline-rounded',
      // Colon form: with a dash Iconify reads this as the (unbundled) material-symbols-light collection.
      light: 'i-material-symbols:light-mode-outline-rounded',
      loading: 'i-material-symbols-progress-activity',
      menu: 'i-material-symbols-menu-rounded',
      minus: 'i-material-symbols-remove-rounded',
      plus: 'i-material-symbols-add-rounded',
      success: 'i-material-symbols-check-circle-outline-rounded',
      system: 'i-material-symbols-desktop-windows-outline-rounded',
      warning: 'i-material-symbols-warning-outline-rounded',
    },
  },
})
