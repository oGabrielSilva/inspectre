import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { describe, expect, it } from 'vitest';

const root = (path: string) => fileURLToPath(new URL(`../../${path}`, import.meta.url));
const FORBIDDEN = /fonts\.googleapis|fonts\.gstatic|api\.iconify|simplesvg|unisvg/;

describe('o app abre sem internet', () => {
  it('o index.html não carrega fontes de fora', () => {
    expect(readFileSync(root('index.html'), 'utf8')).not.toMatch(FORBIDDEN);
  });

  it('a CSP só libera o próprio app, o IPC do Tauri e a API do GitHub para buscar atualização', () => {
    const conf = JSON.parse(readFileSync(root('src-tauri/tauri.conf.json'), 'utf8'));
    const csp: Record<string, string> = conf.app.security.csp;
    for (const [directive, value] of Object.entries(csp)) {
      const allowed =
        directive === 'connect-src'
          ? /^(http:\/\/ipc\.localhost|https:\/\/api\.github\.com)$/
          : /^http:\/\/ipc\.localhost$/;
      const external = value.match(/https?:\/\/[^\s]+/g) ?? [];
      expect(
        external.filter((url) => !allowed.test(url)),
        directive,
      ).toEqual([]);
    }
    // Exatamente um host externo, e só para conexões: nada de script, estilo, fonte ou imagem de fora.
    expect(csp['connect-src']).toBe("'self' ipc: http://ipc.localhost https://api.github.com");
  });

  it('a webview se identifica só como Inspectre/<versão>, sem sistema nem navegador', () => {
    const conf = JSON.parse(readFileSync(root('src-tauri/tauri.conf.json'), 'utf8'));
    const pkg = JSON.parse(readFileSync(root('package.json'), 'utf8'));
    expect(conf.version).toBe(pkg.version);
    for (const window of conf.app.windows) {
      expect(window.userAgent).toBe(`Inspectre/${conf.version}`);
    }
  });

  it('as fontes vêm de pacotes empacotados no build', () => {
    const main = readFileSync(root('src/main.ts'), 'utf8');
    expect(main).toContain('@fontsource-variable/google-sans-flex');
    expect(main).toContain('@fontsource-variable/google-sans-code');
  });

  it('os ícones são empacotados no build, inclusive os citados em arquivos .ts', () => {
    const vite = readFileSync(root('vite.config.ts'), 'utf8');
    expect(vite).toMatch(/clientBundle/);
    expect(vite).toMatch(/globInclude/);
  });

  it('o build tira do @iconify/vue a tabela padrão de servidores da API', () => {
    const vite = readFileSync(root('vite.config.ts'), 'utf8');
    expect(vite).toContain('inspectre:sem-api-do-iconify');
  });
});
