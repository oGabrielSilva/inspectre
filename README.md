# Inspectre

Inspetor de hardware gratuito e de código aberto para Windows e Linux, feito com Tauri, Rust e Vue.

![Aba CPU do Inspectre](public/inspectre/cpu.png)

## Download

Baixe a versão mais recente na [página de Releases](https://github.com/oGabrielSilva/inspectre/releases/latest).

| Plataforma    | Arquivo                           |
| ------------- | --------------------------------- |
| Windows x64   | `Inspectre_x.y.z_x64-setup.exe`   |
| Windows x64   | `Inspectre_x.y.z_x64.msi`         |
| Windows ARM64 | `Inspectre_x.y.z_arm64-setup.exe` |
| Windows ARM64 | `Inspectre_x.y.z_arm64.msi`       |
| Linux (deb)   | `Inspectre_x.y.z_amd64.deb`       |
| Linux (rpm)   | `Inspectre-x.y.z-1.x86_64.rpm`    |
| Linux         | `Inspectre_x.y.z_amd64.AppImage`  |

Binário não assinado. Na primeira execução no Windows aparece o aviso "Windows protegeu seu PC". Clique em **Mais informações** e depois em **Executar mesmo assim**.

## Features

- **CPU**: modelo, fabricante, codinome e processo, núcleos físicos e lógicos (P/E em CPUs híbridas), cache L1/L2/L3, lista completa de instruction sets, clock efetivo por núcleo (PDH, com turbo), multiplicador derivado e uso por núcleo ao vivo via eventos emitidos pelo backend (sem polling do frontend).
- **Placa-mãe**: fabricante, modelo, chipset (ponte norte e sul), BIOS, UEFI vs BIOS legado, Secure Boot, TPM (presença e versão sem precisar de admin).
- **Memória**: slots, módulos por slot (tipo, velocidade, rank, faixa de tensão, fabricante, part number) com a SMBIOS crua, frequência da DRAM, configuração de canais lida dos rótulos de slot e banco, uso ao vivo.
- **Gráficos**: adaptadores DXGI, memória dedicada e compartilhada, driver, resolução atual, link PCIe atual e máximo e, em GPU NVIDIA, clocks, temperatura e uso pela NVML.
- **Bench**: SHA-256, AES-256 e crivo de Eratóstenes em single e multi-thread (`rayon` scope), com fator de escalabilidade. Histórico local das execuções, comparação entre duas delas e com [CPUs de referência](docs/bench-referencia.md) enviadas pela comunidade.
- **Relatório**: exporta tudo que o app lê em TXT, HTML ou [JSON documentado](docs/relatorio-json.md), localmente, com seriais, nome da máquina e horário de boot ocultos por padrão.
- **pt-BR e inglês**: segue o idioma do sistema e troca no cabeçalho.
- **Modo avançado (opcional)**: com o driver [PawnIO](https://pawnio.eu) instalado pelo usuário e o app aberto como administrador, lê temperatura, VID e BCLK real da CPU, timings de memória em uso (AMD Zen) e o SPD de cada slot. Vem desligado e só lê. Ver [Modo avançado](#modo-avançado).
- **Captura integrada**: print do conteúdo da janela direto do app, salvo onde você escolher, sem chrome do Windows na imagem.
- **Relatório compartilhável**: link com o relatório de hardware e o bench dentro dele, sem servidor e sem conta. Usa o mesmo JSON da exportação, com prévia do texto exato antes de gerar, seriais e identificadores ocultos por padrão e comparação do bench com outro link. Detalhes em [docs/relatorio-compartilhavel.md](docs/relatorio-compartilhavel.md).

![Aba Placa-mãe](public/inspectre/mainboard.png)

## Stack

- **Tauri 2**: shell desktop sem Electron.
- **Rust**: probes de hardware (`wmi`, `windows-rs` para DXGI, `raw-cpuid`, `sysinfo`, `rayon` para o bench).
- **Vue 3 + TypeScript**: UI.
- **Nuxt UI 4 + Tailwind 4**: design system.
- **vue-i18n**: pt-BR (primário) e inglês.
- **ts-rs**: gera tipos TypeScript a partir dos `struct` Rust durante `cargo test`, sem duplicação manual.

## Por quê

Estudo de Tauri e Rust. Aproveitei pra escrever probes reais de hardware via WMI, DXGI e a instrução CPUID do x86, sem simular dado nenhum. O nome é trocadilho com `inspect` + `Spectre`, a vulnerabilidade de CPU famosa de 2018.

## Status

Versão atual: `v0.3.2` ([changelog](CHANGELOG.md)). Plataformas: Windows 11 e Linux. macOS tem só o esqueleto cross-platform (captura de tela e probes abstraídos).

## Linux

No Linux os probes leem o procfs e o sysfs, sem root:

| Aba       | Fonte                                                                                                                                                                                            |
| --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| CPU       | CPUID (x86) ou `/proc/cpuinfo` (ARM64); caches em `/sys/devices/system/cpu/cpu0/cache`; clock por núcleo, base e máximo pelo cpufreq; temperatura pelo hwmon (`k10temp`, `zenpower`, `coretemp`) |
| Placa-mãe | `/sys/class/dmi/id`; UEFI por `/sys/firmware/efi`; Secure Boot pelo efivarfs; TPM por `/sys/class/tpm`                                                                                           |
| Gráficos  | `/sys/class/drm/card*/device`: IDs, driver, link PCIe atual e máximo, VRAM e temperatura (`amdgpu`); nome pelo `pci.ids` do sistema (pacote `hwdata` ou `pciutils`)                              |
| Memória   | total pelo `/proc/meminfo`; módulos pelo SPD dos drivers `ee1004` (DDR4) e `spd5118` (DDR5)                                                                                                      |

O que fica de fora sem root: o serial da placa-mãe e a versão da SMBIOS (arquivos 0400). Para ler os módulos de memória, o driver de SPD precisa estar carregado (`sudo modprobe ee1004` ou `sudo modprobe spd5118`) e o kernel precisa ter criado os dispositivos no barramento I2C; a aba Memória diz qual dos dois falta.

## Limitações

O estado "TPM habilitado" vem de `Win32_Tpm`, que o Windows só entrega para processo elevado. Sem admin, presença e versão do TPM aparecem normalmente e o estado fica como desconhecido.

Sem o modo avançado, os sensores de temperatura aparecem como `N/A` na maioria dos PCs. Nesse caso o Inspectre roda 100% em user-mode e depende do que o Windows expõe via WMI (`MSAcpi_ThermalZoneTemperature` no namespace `root\WMI`), que raramente está disponível em desktops consumer. Ler esses sensores exige um driver kernel `.sys` assinado, que acessa MSRs e o chip Super I/O em ring 0. O modo avançado resolve isso com o PawnIO, sem driver próprio.

## Modo avançado

Desligado por padrão. Na aba **Avançado**, o usuário liga o modo de forma explícita. O Inspectre não instala driver: ele usa o PawnIO que já estiver instalado.

1. Instale o PawnIO pelo pacote oficial no winget: `winget install --id namazso.PawnIO --exact`. Também dá para baixar o instalador em [pawnio.eu](https://pawnio.eu).
2. Abra o Inspectre como administrador (clique direito > Executar como administrador). Para o modo avançado funcionar, o app inteiro precisa rodar elevado: o driver só aceita conexões de administradores e do SYSTEM, e o Inspectre não pede elevação sozinho nem usa um serviço à parte. Sem elevação, cada seção mostra "acesso negado".
3. Ligue o modo avançado na aba Avançado.

Para remover o PawnIO: `winget uninstall --id namazso.PawnIO --exact`, ou Configurações > Aplicativos > PawnIO > Desinstalar.

Regras:

- **Só leitura.** Todo acesso passa por `ReadOnlyModule` (`src-tauri/src/probes/advanced/driver.rs`). Ele só monta leituras de MSR e de SMN e só usa o protocolo "read byte data" do SMBus, e só nos endereços de SPD (0x50 a 0x57). Qualquer outra função é recusada antes de chegar ao driver.
- **Nada de escrita no SMBus.** O SPD só é lido na página que já está selecionada, e só se for a página 0. No DDR5, o registrador de página (MR11) é relido depois da leitura, e os dados são descartados se ele tiver mudado.

**XMP/EXPO, fabricante e part number não são lidos pelo SPD, e é de propósito.** Esses dados ficam em outras páginas do SPD (página 1 no DDR4, páginas 4 a 6 no DDR5). Para chegar a elas é preciso gravar a seleção de página no SMBus: SPA0/SPA1 no DDR4 e o MR11 do hub SPD5118 no DDR5. O Inspectre não faz essa escrita. Fabricante e part number continuam na aba Memória, que os lê do SMBIOS pelo Windows.

- **Falhas não derrubam o app.** Sem o driver, sem elevação ou sem um módulo, cada seção explica o que faltou e o resto continua funcionando.

O usuário instala só o driver, pelo winget. Os módulos assinados que o Inspectre carrega (`IntelMSR`, `AMDFamily17`, `SmbusI801` e `SmbusPIIX4`, do [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) 0.2.12, LGPL-2.1) vêm dentro do instalador Windows x64.

- No release, o workflow roda `scripts/fetch-pawnio-modules.sh`, que baixa o zip oficial, confere o SHA-256 do zip e de cada módulo e falha se algum divergir.
- O `build.rs` embute os módulos no executável.
- O aviso de terceiros (`src-tauri/data/THIRD-PARTY-NOTICES.txt`, o mesmo do pci.ids) traz a seção do PawnIO.Modules com o texto completo da LGPL-2.1. Ele vai no instalador e aparece no diálogo "Sobre".
- Cada GitHub release traz anexo o código-fonte do PawnIO.Modules 0.2.12 (`PawnIO.Modules-0.2.12-source.zip`, com SHA-256 conferido), como pede a LGPL-2.1 §4. O upstream fica em [namazso/PawnIO.Modules](https://github.com/namazso/PawnIO.Modules/tree/0.2.12).
- O build Windows x64 do release roda com `INSPECTRE_REQUIRE_PAWNIO_MODULES=1`, e o `build.rs` falha se faltar algum módulo. O CI roda o mesmo download e os testes Rust com os módulos embutidos.
- O repositório não guarda binários. Para desenvolver com os módulos, rode `bash scripts/fetch-pawnio-modules.sh`; veja o [README](src-tauri/pawnio-modules/README.md) da pasta.

Riscos conhecidos: o FACEIT bloqueia o PawnIO (issue #1 do repositório do driver). A documentação oficial não diz nada sobre Integridade de Memória (HVCI), sobre a lista de bloqueio de drivers da Microsoft nem sobre outros antitrapaças.

## Build do código

Pré-requisitos: Rust 1.95+, Node 22.13+, Yarn 1, e o WebView2 Runtime (vem com Windows 11). No Linux, as bibliotecas de desenvolvimento do WebKitGTK 4.1 e as do `xcap` (lista no job `rust-linux` de `.github/workflows/ci.yml`).

```bash
yarn install
yarn tauri dev
```

Build de release:

```bash
yarn tauri build
```

Os bundles ficam em `src-tauri/target/release/bundle/`.

## Testes

```bash
yarn test             # vitest: streams, bench, relatório, i18n e tabela de referência
yarn lint && yarn format:check
cd src-tauri
cargo test            # lógica dos probes, captura, streams e bench
cargo test -- --ignored --nocapture   # imprime o snapshot do hardware desta máquina
```

Toda chave de tradução nova precisa existir em `src/i18n/locales/pt-BR` e em `src/i18n/locales/en`; um teste confere as duas árvores.

O workflow `CI` roda tudo isso (mais `cargo clippy` e `cargo fmt --check`) em cada push na `main` e em cada pull request.

## Estrutura

```
src/                       Frontend Vue 3
  components/ui/App*.vue   Wrappers semânticos sobre Nuxt UI (API pública de UI)
  components/features/     UI específica de cada aba
  composables/             useFeedback, useHardwareProbe, streams ao vivo e bench
  i18n/locales/<idioma>/   Traduções por feature (pt-BR e en, mesmas chaves)
  shared/report/           Montagem, ocultação e renderização do relatório
  shared/bench/            Comparação do bench e tabela de referência

data/bench-reference.json  CPUs de referência (só medições reais)
docs/                      Formato do relatório JSON e da tabela de referência
  shared/generated/        Tipos gerados por ts-rs (não editar à mão)
  shared/share/            Link do relatório compartilhável

src-tauri/
  src/commands/            Borda Tauri por domínio (captura, streams ao vivo, bench)
  src/probes/              Probes de hardware por domínio
  src/error.rs             Enum InspectreError com serde tag "code"
```

## Licença

[MIT](LICENSE).
