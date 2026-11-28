# Relatório compartilhável (v0.7)

O Inspectre gera um link público com o relatório de hardware e o resultado do bench, sem servidor e sem conta. Quem recebe o link vê o relatório no navegador e pode comparar o bench com o próprio.

## Como funciona

1. O usuário clica em **Compartilhar relatório** no topo da janela.
2. O painel mostra a prévia, em versão legível e no JSON exato. O usuário escolhe as seções. Os números de série ficam desligados por padrão.
3. **Gerar link e copiar** comprime o JSON da prévia e copia o link para a área de transferência. O app não faz nenhuma requisição.
4. Quem abre o link vê o relatório numa página estática da landing page (`/r/`), lido e mostrado só no navegador.

```
https://ogabrielsilva.github.io/inspectre/r/#v1.<base64url(zlib(json utf-8))>
```

O navegador nunca envia ao servidor a parte depois do `#`. O GitHub Pages entrega a página `/r/` e não recebe o relatório.

## Privacidade

- Nada sai da máquina sem ação do usuário: "gerar" monta o link na memória e "copiar" escreve na área de transferência. O relatório só sai quando o usuário cola o link em algum lugar.
- Seriais da placa-mãe e dos módulos de memória só entram com a chave ligada. Desligada, o campo `serial` nem existe no JSON.
- Ficam sempre de fora: horário de boot, IDs PCI de subsistema, resolução e frequência da tela, data do driver, dados do chassi.
- A data do relatório vai sem hora (`AAAA-MM-DD`).
- Mudar qualquer opção descarta o link gerado, para que o link copiado sempre bata com a prévia.
- Limite: quem tem o link vê tudo, e um link que já foi enviado não tem como ser apagado. O painel avisa isso.

## Abuso e relatórios falsos

- Não há onde gravar nada, então não há spam nem moderação.
- Um relatório falso é trivial de montar: basta editar o JSON. O app e a página mostram o selo **Autodeclarado, não verificado**. Uma assinatura com chave embutida num app de código aberto não impediria a fraude, porque a chave seria extraída.
- O zlib carrega um Adler-32, que pega link cortado ou corrompido sem querer. Não é prova de autenticidade.
- Quem abre um link trata o conteúdo como entrada de terceiros: link de até 16 KiB, JSON de até 64 KiB descomprimido (a leitura para no limite, contra bomba de compressão), cada campo validado, campo extra descartado, textos de até 256 caracteres e nada renderizado como HTML.

## Formato `inspectre.report/1`

Definido em [`src/shared/share/schema.ts`](../src/shared/share/schema.ts). É um contrato público e estável, separado dos tipos internos dos probes. Seções ausentes ou desligadas viram `null`.

| Campo                     | Conteúdo                                                                                                           |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `schema`                  | sempre `"inspectre.report/1"`                                                                                      |
| `appVersion`, `createdOn` | versão do app e data sem hora                                                                                      |
| `cpu`                     | nome, fabricante, codinome, soquete, família/modelo/stepping, núcleos, threads, clocks, caches em KB, instruções   |
| `mainboard`               | fabricante, modelo, revisão, BIOS, tipo de firmware, Secure Boot, versão do TPM; `serial` opcional                 |
| `memory`                  | total, slots, canais, ECC e módulos (slot, tamanho, tipo, velocidades, fabricante, part number; `serial` opcional) |
| `graphics`                | adaptadores: nome, fabricante, tipo, memória dedicada, driver                                                      |
| `bench`                   | `benchVersion` e, por carga (`sha256`, `aes256`, `prime`), vazão em 1 thread e multi-thread, threads e escala      |

Mudanças no formato:

- Campo novo opcional mantém `/1`. O validador descarta o que não conhece, então links antigos e novos continuam abrindo.
- Campo removido, renomeado ou com outro significado vira `inspectre.report/2`.
- Mudar as cargas do bench sobe `benchVersion`. Resultados de versões diferentes não se comparam.

### Dependência com a v0.4

A v0.4 (exportar TXT/HTML/JSON local) ainda não tinha formato JSON quando este formato foi definido. A proposta é que o JSON exportado pela v0.4 seja este mesmo `inspectre.report/1`, ou um superconjunto que reuse estes campos, para que exportar e compartilhar mostrem os mesmos dados. A tabela de CPUs de referência da v0.4 entra na comparação do bench pela mesma função `compareBench`.

## Comparação do bench

- No app, a aba Bench tem **Comparar com um link**: cola-se um link e o resultado aparece lado a lado com o deste PC, por carga e modo, com a diferença em porcentagem. O link é lido localmente, sem acessar a internet.
- A página `/r/` usa o mesmo `compareBench` para comparar o relatório aberto com outro link e com a tabela de referência da v0.4.
- Não existe ranking agregado: isso exigiria um backend (caminho C da proposta), com custo, LGPD e moderação.

## Página `/r/` da landing page (pendente)

A landing page está no branch `feat/landing-page` (Nuxt 4, em `site/`), ainda fora da `main`. Este PR não inclui a página. Quando a landing page entrar:

1. Criar `site/app/pages/r/index.vue`, só no cliente (`<ClientOnly>` ou `ssr: false` na rota), porque o fragmento só existe no navegador.
2. Ler `location.hash` e chamar `openReportLink` de `src/shared/share/view.ts`. Em caso de erro, mostrar `share.errors.<código>`.
3. Renderizar com `describeReport` (mesma lógica do `ReportView.vue` do app), com o selo "Autodeclarado, não verificado" sempre visível.
4. Campo "comparar com outro link" usando `compareBench`.
5. `noindex` na rota, para buscadores não indexarem relatórios.
6. Não carregar analytics nem script de terceiros nessa rota.
7. Reusar as chaves `share.*` do app nos textos (pt-BR e en).

Até lá, o link aponta para uma rota que ainda não existe. O painel avisa isso.

## Código

| Arquivo                                              | Papel                                                               |
| ---------------------------------------------------- | ------------------------------------------------------------------- |
| `src/shared/share/codec.ts`                          | link: compressão, base64url, limites                                |
| `src/shared/share/schema.ts`                         | tipos do formato `inspectre.report/1`                               |
| `src/shared/share/report.ts`                         | monta o relatório a partir dos probes e valida o que vem de um link |
| `src/shared/share/view.ts`                           | abre o link, versão legível, comparação do bench                    |
| `src/composables/useShareReport.ts`                  | estado do painel                                                    |
| `src/components/features/share/`                     | painel e visualização                                               |
| `src/components/features/bench/BenchCompareCard.vue` | comparar com um link                                                |
