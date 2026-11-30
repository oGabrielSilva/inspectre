// Fails if the app would fetch anything from the internet when it opens: Google Fonts or the Iconify API in
// index.html, in the CSP of tauri.conf.json or in the built bundle (dist/). Run after `yarn build`.
import { readFileSync, readdirSync, statSync, existsSync } from 'node:fs';
import { join } from 'node:path';

export const FORBIDDEN = [
  'fonts.googleapis.com',
  'fonts.gstatic.com',
  'api.iconify.design',
  'api.simplesvg.com',
  'api.unisvg.com',
];

function files(dir) {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    return statSync(path).isDirectory() ? files(path) : [path];
  });
}

const targets = ['index.html', 'src-tauri/tauri.conf.json'];
if (existsSync('dist')) {
  targets.push(...files('dist').filter((file) => /\.(html|js|css|json)$/.test(file)));
} else {
  console.warn('dist/ não existe: rode `yarn build` antes para checar o bundle.');
}

const hits = targets.flatMap((file) => {
  const text = readFileSync(file, 'utf8');
  return FORBIDDEN.filter((host) => text.includes(host)).map((host) => `${file}: ${host}`);
});

if (hits.length > 0) {
  console.error(`O app buscaria recursos na internet ao abrir:\n${hits.join('\n')}`);
  process.exit(1);
}
console.log(`Nenhum endereço externo em ${targets.length} arquivo(s).`);
