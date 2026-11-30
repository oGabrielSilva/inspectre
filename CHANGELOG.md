# Changelog

Todas as mudanças relevantes do Inspectre. O formato segue o [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa [versionamento semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

## [0.3.2] - 2026-11-30

### Adicionado

- No pé do menu lateral, a versão do app (lida em runtime) e o botão "Buscar atualização", que consulta a última release no GitHub e diz se você está na versão mais recente ou se há versão nova, com um botão que abre a página da release no navegador. O app só avisa: não baixa nem instala nada.
- Checagem automática ao abrir, no máximo uma vez por dia, que só aparece no menu lateral quando há versão nova (sem modal; com o menu recolhido, um ponto no ícone). Dá para desligar no mesmo lugar; a escolha fica salva.

### Alterado

- A Content Security Policy libera `https://api.github.com` só para conexões (`connect-src`), e a webview se identifica apenas como `Inspectre/<versão>`. A consulta é um GET anônimo, sem cookies, referrer nem dados do PC.
- Landing page e `llms.txt`: o texto de privacidade diz que a única conexão que o app faz por conta própria é perguntar ao GitHub, uma vez por dia, se há versão nova, e que isso pode ser desligado.

## [0.3.1] - 2026-11-30

### Adicionado

- Landing page: a página `/r/` (e `/en/r/`) abre o link compartilhável no navegador, sem instalar nada. O relatório é lido só no navegador, com o mesmo código do app, aparece como texto e com o selo "Autodeclarado, não verificado". A página tem `noindex`, fica fora do sitemap e carrega uma Content-Security-Policy estrita. Como o site é publicado à parte, os links gerados pela 0.3.0 passam a abrir sem uma versão nova do app.

### Alterado

- O painel "Compartilhar relatório" diz que quem recebe o link abre em qualquer navegador, em vez de avisar que a página ainda não existe.
- O app não busca mais nada na internet ao abrir. As fontes Google Sans Flex e Google Sans Code vêm empacotadas no app (OFL-1.1), e os ícones também (coleção Lucide, ISC), em vez de virem do Google Fonts e da API do Iconify.
- A Content Security Policy fechou: sem domínios do Google e do Iconify, só o próprio app e o IPC do Tauri.
- O aviso de terceiros, no diálogo "Sobre" e no instalador, traz as licenças das fontes e dos ícones.

### Infra

- O CI falha se o `index.html`, a CSP ou o bundle voltarem a citar o Google Fonts ou a API do Iconify.

## [0.3.0] - 2026-11-29

### Adicionado

- Relatório completo exportável em TXT, HTML e JSON, gerado e salvo localmente (botão de arquivo no cabeçalho). Seriais, o nome da máquina e o horário de boot saem ocultos por padrão; incluí-los é uma opção explícita de cada exportação. O formato JSON é versionado e documentado em `docs/relatorio-json.md`.
- Sistema operacional (nome, versão, kernel, arquitetura) no relatório, pelo comando `os_info`.
- Histórico local do bench: cada execução fica gravada na pasta de dados do app (até 100) e pode ser apagada. A aba Bench compara duas execuções, ou uma execução com uma CPU de referência, por carga, em single e multi-thread, com resumo pela média geométrica.
- Tabela versionada de CPUs de referência em `data/bench-reference.json`, validada no CI, com formato em `docs/bench-referencia.md` e modelos de issue e PR para contribuições. Começa vazia: só entram medições reais, com a origem de cada uma.
- Interface completa em inglês, além do pt-BR. O idioma segue o sistema na primeira abertura e pode ser trocado no cabeçalho; a escolha fica salva.
- Probes nativos no Linux, sem root: CPU por CPUID ou `/proc/cpuinfo`, caches em sysfs, clock por núcleo pelo cpufreq e temperatura pelo hwmon (`k10temp`, `zenpower`, `coretemp`); placa-mãe e BIOS por `/sys/class/dmi/id`, UEFI, Secure Boot e TPM; GPU por `/sys/class/drm` com link PCIe, VRAM e temperatura do `amdgpu`; módulos de memória pelo SPD dos drivers `ee1004` e `spd5118`.
- A aba Gráficos mostra o link PCIe atual e máximo e a temperatura da GPU quando o sistema informa.
- A aba Memória explica quando o SPD não pode ser lido: falta o driver, faltam os dispositivos I2C ou precisa de root.
- Job de CI com clippy e testes no Linux, que também imprime o snapshot do hardware do runner.
- Modo avançado (aba Avançado), opcional e desligado por padrão. Usa o driver [PawnIO](https://pawnio.eu) que o próprio usuário instalou: o Inspectre acha a instalação pelo registro, carrega o `PawnIOLib.dll` e os módulos oficiais assinados. Não instala driver nenhum.
  - CPU: temperatura do pacote, TjMax, tensão (VID) e BCLK real. Intel via `IntelMSR`; AMD Zen via `AMDFamily17`. No Zen 4/5 (SVI3) a tensão fica de fora, porque só sai da tabela da SMU.
  - Timings em uso no AMD Zen (UMC pelo SMN): clock da DRAM, CL, tRCD, tRP, tRAS, tRC, command rate. Intel (MCHBAR) ainda não.
  - SPD por slot pelo SMBus (`SmbusI801`/`SmbusPIIX4`): tipo, densidade e timings JEDEC da página 0, mais a temperatura do hub SPD5118 no DDR5.
- O instalador Windows x64 traz os quatro módulos assinados do PawnIO.Modules 0.2.12 (LGPL-2.1), baixados no release com SHA-256 fixo, mais o aviso de terceiros. O usuário instala só o driver: `winget install --id namazso.PawnIO --exact`.
- Só leitura: o acesso ao driver passa por um guard que só monta leituras de MSR, SMN e "read byte data" nos endereços 0x50-0x57. Fabricante, part number e XMP/EXPO ficam em páginas do SPD que exigem escrita no SMBus, então não aparecem.
- Relatório compartilhável: o botão **Compartilhar relatório** gera um link com o relatório dentro dele, depois do `#`. Nada é enviado. A prévia mostra o JSON exato que vai no link (o mesmo formato `inspectre-report` da exportação), e seriais e identificadores ficam ocultos por padrão. Detalhes em [docs/relatorio-compartilhavel.md](docs/relatorio-compartilhavel.md).
- Aba Bench: a comparação aceita um link colado como base. O link é lido localmente e aparece com o selo "Autodeclarado, não verificado".
- Clock efetivo por núcleo no Windows, pelo contador PDH `Processor Information\% Processor Performance` × `Processor Frequency` (o mesmo número do Gerenciador de Tarefas, com turbo). Sem o PDH, volta ao sysinfo, e a tela diz de onde o clock veio.
- Multiplicador derivado (clock efetivo do núcleo mais rápido / `ExtClock`, 100 MHz quando o WMI não informa), marcado como aproximado.
- Núcleos P/E em CPUs híbridas, pela leaf 0x1A do CPUID lida em cada processador lógico. Os núcleos ganham rótulo P/E no card de uso.
- Lista de instruções completa: AVX-512 por subconjunto, AVX-VNNI, AMX, VAES, VPCLMULQDQ, GFNI, SHA, ADX, VT-x/AMD-V e outras (até 66 nomes; eram 16).
- Tabela de codenames maior (Intel desde Nehalem, AMD desde Bulldozer), com processo em nm e desempate por stepping em Kaby Lake / Coffee Lake.
- Chipset (ponte norte e sul) e link PCIe atual e máximo da GPU, no Windows pelo SetupAPI e por um recorte do `pci.ids` embutido (BSD-3-Clause).
- SMBIOS tipo 17 crua (`GetSystemFirmwareTable('RSMB')`): rank e tensões mínima e máxima por módulo, e frequência da DRAM.
- GPU NVIDIA pela NVML (clocks, temperatura, uso, consumo, VRAM, VBIOS e núcleos CUDA), com `nvml.dll` carregada só se existir e inicializada uma vez por processo.
- Diálogo "Sobre" com as licenças de terceiros; o mesmo texto vai como `THIRD-PARTY-NOTICES.txt` no instalador.

### Alterado

- A velocidade dos módulos de memória aparece em MT/s, a unidade real da taxa DDR, em vez de GHz.
- O resultado do bench traz `benchVersion`. Resultados de versões diferentes das cargas não são tratados como comparáveis.

## [0.2.0] - 2026-11-28

### Segurança

- A captura de tela não aceita mais caminhos vindos do webview. O diálogo de salvar roda no Rust e o PNG é gravado direto no destino escolhido. O comando `save_capture`, que copiava qualquer arquivo para qualquer caminho, foi removido.
- O nome da seção é sanitizado antes de virar nome de arquivo, o que fecha um path traversal.
- O webview perdeu as permissões `opener:allow-open-path` com escopo `**`, `opener:default` e `dialog:default`. O botão "Abrir" chama `open_last_capture`, que só abre o último arquivo salvo.
- Content Security Policy definida no `tauri.conf.json`.
- O comando de desenvolvimento `save_icon_source` recusa chamadas em build de release.
- `yarn audit` zerado, com vue-i18n 11.4.24, vite 6.4.6, vitest 5 e vue-tsc 3. `cargo update` aplicado nas dependências Rust.

### Corrigido

- TPM aparecia como ausente para usuário sem admin. Presença e versão agora vêm do TBS (`Tbsi_GetDeviceInfo`).
- Configuração de canais de memória: o canal agora também é lido do `BankLabel` (MSI, por exemplo, usa "P0 CHANNEL A"). Sem rótulo, quatro pentes não viram mais "quad channel"; o resultado fica como desconhecido.
- Tipo de memória SMBIOS segue a especificação (0x12 DDR, 0x13 DDR2, 0x14 DDR2 FB-DIMM). ECC não conta mais paridade.
- APUs AMD (Radeon 780M, Vega, "Radeon Graphics") são classificadas como integradas. Duas GPUs do mesmo modelo não herdam mais o driver e a resolução da primeira.
- Corrida nos streams ao vivo de CPU e memória: trocar de aba rápido podia deixar o stream rodando para sempre ou vazar o listener.
- Erros do bench aparecem na tela, e não dá mais para rodar dois benches em paralelo saindo e voltando da aba.
- O bench usa `black_box` para o otimizador não descartar o trabalho medido.

### Alterado

- Os streams ao vivo reaproveitam o `System` do sysinfo e a conexão WMI entre ticks. A memória não enumera mais todos os processos a cada segundo, e a temperatura deixa de ser consultada a cada tick quando o sensor não existe.
- A tabela de módulos de memória mostra o banco abaixo do slot.
- Cada aba é carregada sob demanda, e a aba Lab sai do bundle de release.
- README com os pré-requisitos reais (Rust 1.95+, Node 22.13+) e os nomes reais dos instaladores Linux.

### Infra

- Novo workflow `CI` com Prettier, ESLint, vitest, build com vue-tsc, rustfmt, clippy, `cargo test` e checagem de sincronia dos tipos do ts-rs.
- `.gitattributes` com `eol=lf`, para os tipos gerados não mudarem de fim de linha a cada `cargo test` no Windows.
- Testes unitários para canais de memória, SMBIOS, ECC, TPM, GPU, captura, streams e bench.

## [0.1.0] - 2026-05-16

Primeira versão pública: abas CPU, placa-mãe, memória, gráficos e bench, captura de tela integrada e instaladores para Windows x64, Windows ARM64 e Linux.

[0.3.2]: https://github.com/oGabrielSilva/inspectre/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/oGabrielSilva/inspectre/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/oGabrielSilva/inspectre/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/oGabrielSilva/inspectre/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/oGabrielSilva/inspectre/releases/tag/v0.1.0
