# Bench: histórico e CPUs de referência

## Histórico local

Cada execução do bench é gravada em `bench-history.json`, na pasta de dados do app (`%APPDATA%\com.gabrielsv.inspectre` no Windows, `~/.local/share/com.gabrielsv.inspectre` no Linux). O arquivo guarda as 100 execuções mais recentes e nunca sai da máquina. Na aba Bench dá para comparar quaisquer duas execuções, ou uma execução com uma CPU de referência, e apagar execuções.

Se o arquivo ficar ilegível, o app o renomeia para `bench-history.corrupt-<data>.json` e recomeça o histórico.

## Versão do bench

`BENCH_VERSION`, em `src-tauri/src/probes/bench/mod.rs`, identifica o que as cargas medem (algoritmo, tamanho do bloco, limite do crivo). Todo resultado leva esse número em `benchVersion`. A comparação avisa quando as versões diferem, porque aí os números não medem a mesma coisa.

Mudou uma carga? Suba `BENCH_VERSION`. As entradas antigas da tabela de referência continuam lá, marcadas com a versão em que foram medidas.

## Tabela de referência

Arquivo: [`data/bench-reference.json`](../data/bench-reference.json). Ele vai junto no app e aparece como "CPUs de referência" na aba Bench.

Regra principal: **só medições reais, com a origem de cada uma.** A tabela começou vazia de propósito. Número estimado, copiado de outro benchmark ou "de cabeça" não entra.

### Formato

```json
{
  "schemaVersion": 1,
  "entries": [
    {
      "id": "amd-ryzen-7-5800x-win11-1",
      "cpu": "AMD Ryzen 7 5800X 8-Core Processor",
      "cores": 8,
      "threads": 16,
      "os": "Windows 11 Pro 24H2",
      "appVersion": "0.4.0",
      "benchVersion": 1,
      "durationSecs": 3,
      "results": {
        "sha256": { "single": 0, "multi": 0 },
        "aes256": { "single": 0, "multi": 0 },
        "prime": { "single": 0, "multi": 0 }
      },
      "source": {
        "kind": "contribution",
        "contributor": "usuario-do-github",
        "url": "https://github.com/oGabrielSilva/inspectre/issues/123",
        "measuredAt": "2026-11-28"
      },
      "notes": "opcional: refrigeração, plano de energia, BIOS"
    }
  ]
}
```

(Os zeros acima marcam onde vão os números; uma entrada com zero é recusada.)

| Campo                | Regra                                                                                                                                                                       |
| -------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `id`                 | kebab-case (`[a-z0-9-]`), único na tabela                                                                                                                                   |
| `cpu`                | nome exatamente como o Inspectre mostra na aba CPU                                                                                                                          |
| `cores`, `threads`   | inteiros positivos, `threads >= cores`                                                                                                                                      |
| `os`                 | sistema e versão                                                                                                                                                            |
| `appVersion`         | versão do Inspectre usada, `X.Y.Z`                                                                                                                                          |
| `benchVersion`       | `report.benchVersion` do JSON exportado                                                                                                                                     |
| `durationSecs`       | duração por fase usada (1 a 30; o app usa 3)                                                                                                                                |
| `results.<carga>`    | `single` e `multi` em vazão por segundo: B/s para `sha256` e `aes256`, números/s para `prime`                                                                               |
| `source.kind`        | `maintainer` (medido pelo mantenedor) ou `contribution`                                                                                                                     |
| `source.contributor` | usuário do GitHub; obrigatório em `contribution`                                                                                                                            |
| `source.url`         | obrigatório. Em `contribution`: a issue ou o PR deste repositório com o relatório JSON anexado. Em `maintainer`: o PR ou o commit deste repositório que adicionou a medição |
| `source.measuredAt`  | data da medição, `AAAA-MM-DD`                                                                                                                                               |
| `notes`              | opcional                                                                                                                                                                    |

Os valores de `results` saem direto do relatório JSON: `bench.report.<carga>.singleThread.throughput` e `bench.report.<carga>.multiThread.throughput`.

O teste `src/shared/bench/__tests__/reference.test.ts` valida o arquivo inteiro no CI; um PR com entrada inválida falha.

### Como contribuir

1. Feche os programas pesados e deixe o PC na tomada (notebook) com o plano de energia padrão.
2. Rode o bench na aba Bench do Inspectre.
3. Exporte o relatório em **JSON**, com "Incluir seriais e identificadores" **desligado**.
4. Abra uma issue com o modelo [Medição para a tabela de referência](https://github.com/oGabrielSilva/inspectre/issues/new?template=bench-reference.yml) (o botão "Enviar minha medição" na aba Bench abre esse formulário; em inglês, o botão abre a [versão em inglês](https://github.com/oGabrielSilva/inspectre/issues/new?template=bench-reference-en.yml)) e anexe o JSON.
5. Quem revisar confere o JSON e adiciona a entrada por PR, com `source.url` apontando para a issue. Se preferir abrir o PR você mesmo, use o modelo de PR `bench-reference` (acrescente `?template=bench-reference.md` ao link de comparação do PR).

Uma CPU pode ter mais de uma entrada (sistemas ou máquinas diferentes); use um sufixo no `id`.
