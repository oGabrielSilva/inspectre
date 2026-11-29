# Formato JSON do relatório

O botão **Exportar relatório** (ícone de arquivo no cabeçalho) gera o relatório em TXT, HTML ou JSON. Os três saem do mesmo objeto; o TXT e o HTML são só apresentações traduzidas dele. Este documento descreve o JSON, que é o formato estável para outros programas (e para a validação compartilhável prevista na v0.7).

O arquivo é gerado e salvo localmente. Nada é enviado para a internet.

## Identificação e versão

| Campo           | Valor                       |
| --------------- | --------------------------- |
| `format`        | sempre `"inspectre-report"` |
| `formatVersion` | inteiro, hoje `1`           |

Regras de versão:

- Campo novo **não** sobe `formatVersion`. Quem lê deve ignorar campos que não conhece.
- `formatVersion` sobe quando um campo existente muda de tipo ou de sentido, ou sai.
- O código que define a versão é `REPORT_FORMAT_VERSION` em `src/shared/report/build.ts`.

## Estrutura

```jsonc
{
  "format": "inspectre-report",
  "formatVersion": 1,
  "generatedAt": "2026-11-28T15:30:00.000Z", // ISO 8601, UTC
  "generator": { "name": "Inspectre", "version": "0.4.0" },
  "locale": "pt-BR", // idioma do TXT/HTML; não muda o JSON
  "privacy": {
    "identifiersIncluded": false,
    "redactedFields": ["os.hostname", "mainboard.serial", "memory.modules[0].serial"],
  },
  "os": { ... },        // OsInfo ou null
  "cpu": { ... },       // CpuInfo ou null
  "mainboard": { ... }, // MainboardInfo ou null
  "memory": { ... },    // MemoryInfo ou null
  "graphics": { ... },  // GraphicsInfo ou null
  "bench": { ... },     // BenchHistoryEntry ou null
  "errors": [{ "section": "cpu", "code": "wmi" }],
}
```

### Seções

Cada seção é exatamente o que o comando Tauri correspondente devolve. Os tipos são definidos uma vez nos `struct` Rust e gerados em TypeScript por `ts-rs` em `src/shared/generated/`. As chaves estão em camelCase.

| Seção       | Comando          | Tipo (Rust → TS)                                                     |
| ----------- | ---------------- | -------------------------------------------------------------------- |
| `os`        | `os_info`        | `probes::os::OsInfo` → `OsInfo.ts`                                   |
| `cpu`       | `cpu_info`       | `probes::cpu::CpuInfo` → `CpuInfo.ts`                                |
| `mainboard` | `mainboard_info` | `probes::mainboard::MainboardInfo` → `MainboardInfo.ts`              |
| `memory`    | `memory_info`    | `probes::memory::MemoryInfo` → `MemoryInfo.ts`                       |
| `graphics`  | `graphics_info`  | `probes::graphics::GraphicsInfo` → `GraphicsInfo.ts`                 |
| `bench`     | `bench_history`  | `probes::bench::history::BenchHistoryEntry` → `BenchHistoryEntry.ts` |

- Valor ausente é `null`, nunca string vazia ou `"N/A"`.
- `bench` é a execução mais recente do histórico local, ou `null` se o bench nunca rodou nesta máquina. Dentro dela, `report.benchVersion` diz qual versão das cargas foi medida (veja [bench-referencia.md](bench-referencia.md)).
- Uma seção que falhou na leitura fica `null` e aparece em `errors`, com o `code` do erro do backend (`wmi`, `probe`, `internal`...). O relatório não deixa de ser gerado por causa de uma seção.

### Privacidade

Por padrão, todo campo que identifica a máquina, a peça física ou a rede é trocado por `null`. A busca é pelo nome do campo, em qualquer profundidade e sem diferenciar maiúsculas: qualquer nome que contenha `serial`, `uuid`, `guid`, `hostname`, `macAddress`/`mac`, `ipAddress`, `assetTag`, `processorId`, `imei`, `fingerprint`, `bootTime` ou `uptime` (por exemplo `chassisSerial`, `systemUuid`, `MAC`, `bootTimeSec`).

Hoje isso cobre o serial da placa-mãe, o serial de cada módulo de memória, o nome da máquina e o horário de boot (`cpu.bootTimeSec`), que permitiria ligar relatórios diferentes à mesma máquina e sessão. IDs PCI (`vendorId`, `deviceId`, `subsysId`) e os dados da tela continuam no relatório: identificam o modelo, não a máquina. Campos com esses nomes que versões futuras trouxerem já saem ocultos, e um teste lê os tipos gerados em `src/shared/generated/` e falha se aparecer um campo com cara de identificador que o padrão não cubra.

- `privacy.identifiersIncluded`: `true` só quando o usuário ligou "Incluir seriais e identificadores" naquela exportação. A opção volta a desligada sempre que o diálogo de exportação abre ou fecha.
- `privacy.redactedFields`: caminhos dos campos que **tinham valor** e foram ocultados. Um campo que já era `null` não entra na lista. Com isso o leitor distingue "oculto" de "indisponível".

O padrão está em `IDENTIFIER_PATTERN`, em `src/shared/report/redact.ts`.

### Mudanças no formato 1 antes do lançamento

- `cpu.bootTimeSec` passou a ser tratado como identificador: sai `null` por padrão e entra em `privacy.redactedFields`. Como a v0.4 ainda não foi lançada, `formatVersion` continua `1`.
- Campos novos da v0.3, sem mudar `formatVersion`: `cpu.hybrid` (núcleos P/E), `mainboard.chipset` (ponte norte e sul, com IDs PCI), `memory.dramFrequencyMhz`, `memory.modules[].rank`, `minVoltageV` e `maxVoltageV`, `graphics.adapters[].pcieLink` e `graphics.adapters[].nvidia` (clocks, uso, consumo, VRAM, versão do VBIOS e núcleos CUDA). Nenhum deles identifica a máquina: os IDs PCI e a versão do VBIOS descrevem o modelo e o firmware, não a peça.

## Exemplo mínimo

```json
{
  "format": "inspectre-report",
  "formatVersion": 1,
  "generatedAt": "2026-11-28T15:30:00.000Z",
  "generator": { "name": "Inspectre", "version": "0.4.0" },
  "locale": "en",
  "privacy": { "identifiersIncluded": false, "redactedFields": [] },
  "os": null,
  "cpu": null,
  "mainboard": null,
  "memory": null,
  "graphics": null,
  "bench": null,
  "errors": [
    { "section": "os", "code": "internal" },
    { "section": "cpu", "code": "wmi" }
  ]
}
```

## Onde está o código

- Montagem e ocultação: `src/shared/report/build.ts`, `src/shared/report/redact.ts`.
- TXT e HTML: `src/shared/report/sections.ts` (rótulos e formatação) e `src/shared/report/render.ts`. O HTML é um arquivo único, sem script nem recurso externo, e escapa todo valor lido do hardware.
- Gravação: comando `save_report` em `src-tauri/src/commands/report.rs`, que abre o diálogo nativo e garante a extensão do formato.
- Testes: `src/shared/report/__tests__/report.test.ts` e `src/composables/__tests__/useReportExport.test.ts`.
