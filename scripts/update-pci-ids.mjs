// Gera src-tauri/data/pci.ids, o recorte do pci.ids embutido no binário.
//
// Uso: baixe https://pci-ids.ucw.cz/v2.2/pci.ids e rode
//   node scripts/update-pci-ids.mjs caminho/para/pci.ids
//
// O recorte mantém o cabeçalho de licença, todos os vendors e só os devices
// dos fabricantes de chipset e GPU; subsistemas e classes ficam de fora.
// O pci.ids é distribuído sob GPL-2.0-or-later ou BSD-3-Clause; o Inspectre
// usa a opção BSD-3-Clause, compatível com o MIT.
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const DEVICE_VENDORS = new Set([
  '8086', // Intel
  '1022', // AMD
  '1002', // ATI / AMD Radeon
  '10de', // NVIDIA
  '1b21', // ASMedia
  '1106', // VIA
  '1039', // SiS
  '10b9', // ULi
  '1d17', // Zhaoxin
]);

const source = process.argv[2];
if (!source) {
  console.error('uso: node scripts/update-pci-ids.mjs caminho/para/pci.ids');
  process.exit(1);
}

const lines = readFileSync(source, 'utf8').split('\n');
const output = [];
let header = true;
let keepDevices = false;

for (const line of lines) {
  if (header) {
    if (line.startsWith('#') || line === '') {
      output.push(line);
      continue;
    }
    header = false;
    output.push('# Recorte do Inspectre: vendors e devices, sem subsistemas nem classes.');
    output.push('# Gerado por scripts/update-pci-ids.mjs.');
    output.push('');
  }
  if (line.startsWith('C ')) break;
  const vendor = /^([0-9a-f]{4}) {2}/.exec(line);
  if (vendor) {
    keepDevices = DEVICE_VENDORS.has(vendor[1]);
    output.push(line);
  } else if (keepDevices && /^\t[0-9a-f]{4} {2}/.test(line)) {
    output.push(line);
  }
}

const target = fileURLToPath(new URL('../src-tauri/data/pci.ids', import.meta.url));
writeFileSync(target, `${output.join('\n').trimEnd()}\n`);
console.log(`${output.length} linhas gravadas em ${target}`);
