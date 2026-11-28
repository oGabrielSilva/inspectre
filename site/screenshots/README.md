# Capturas da landing page

As imagens de `public/screens` são capturas reais do Inspectre (botão de câmera do próprio app, janela maximizada em 1920 × 1009), sem dados simulados.

1. Capture as abas com o botão de câmera do app e salve como `screenshots/raw/<id>.png` (`cpu`, `mainboard`). A pasta `raw/` não é versionada.
2. Rode `pnpm screens` (precisa do `ffmpeg` no PATH). O script gera as larguras 1600 e 800 em WebP e a imagem Open Graph `public/og/og.png`.
3. Para uma aba nova, adicione o id em `scripts/optimize-screens.mjs` e em `app/utils/screens.ts`, e os textos `screens.<id>` nos dois idiomas.
