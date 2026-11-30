# Relatório compartilhável (v0.7)

O Inspectre gera um link público com o relatório de hardware e o resultado do bench, sem servidor e sem conta. Quem recebe o link vê o relatório no navegador e pode comparar o bench com o próprio.

## Como funciona

1. O usuário clica em **Compartilhar relatório** no topo da janela.
2. O painel lê os mesmos dados da exportação: probes locais e a execução mais recente do histórico do bench.
3. A prévia mostra o relatório em versão legível e no JSON exato. O usuário escolhe as seções. Seriais e identificadores ficam ocultos por padrão.
4. **Gerar link e copiar** comprime o JSON da prévia e copia o link para a área de transferência. O app não faz nenhuma requisição.
5. Quem abre o link vê o relatório numa página estática da landing page (`/r/`), lido e mostrado só no navegador.

```
https://ogabrielsilva.github.io/inspectre/r/#v1.<base64url(zlib(json utf-8))>
```

O navegador nunca envia ao servidor a parte depois do `#`. O GitHub Pages entrega a página `/r/` e não recebe o relatório.

## Formato

O conteúdo do link é o mesmo relatório `inspectre-report` (`formatVersion: 1`) da exportação em JSON, descrito em [relatorio-json.md](relatorio-json.md). Ele é montado pelo mesmo `buildReport` e tem a mesma ocultação de identificadores. Exportar e compartilhar mostram, portanto, os mesmos dados.

O link só acrescenta duas coisas:

- **Seções escolhidas:** uma seção desmarcada vira `null` e sai de `errors`.
- **Versão do link:** o prefixo `v1.` diz como o JSON foi codificado (zlib + base64url). Ele muda só se a codificação mudar. A versão do conteúdo continua sendo `formatVersion`.

## Privacidade

- Nada sai da máquina sem ação do usuário: "gerar" monta o link na memória e "copiar" escreve na área de transferência. O relatório só sai quando o usuário cola o link em algum lugar.
- Seriais, nome da máquina e os demais nomes de `IDENTIFIER_KEYS` saem como `null`, a não ser que o usuário ligue **Incluir seriais e identificadores**. `privacy.redactedFields` lista o que foi ocultado.
- A prévia mostra o JSON exato, e a versão legível é lida desse mesmo JSON, como quem recebe o link vai ler.
- Mudar qualquer opção descarta o link gerado, para que o link copiado sempre bata com a prévia. As opções ficam travadas durante a geração, e uma geração cuja prévia mudou no meio é descartada sem copiar.
- Sem `CompressionStream`/`DecompressionStream` (WebKitGTK antigo), o painel e a comparação mostram uma mensagem própria em vez de falhar.
- A hora de `generatedAt` fica fixa desde a leitura dos dados, para a prévia não mudar sozinha.
- Limite: quem tem o link vê tudo, e um link que já foi enviado não tem como ser apagado. O painel avisa isso.
- Como na exportação, o horário em que a máquina foi ligada (`cpu.bootTimeSec`) também sai como `null` com os identificadores desligados. Continuam no link os IDs PCI do adaptador de vídeo, a resolução e a frequência da tela e a hora exata da geração e da execução do bench, que não identificam a peça mas ajudam a reconhecer a máquina.

## Abuso e relatórios falsos

- Não há onde gravar nada, então não há spam nem moderação.
- Um relatório falso é trivial de montar: basta editar o JSON. O app e a página mostram o selo **Autodeclarado, não verificado**. Uma assinatura com chave embutida num app de código aberto não impediria a fraude, porque a chave seria extraída.
- O zlib carrega um Adler-32, que pega link cortado ou corrompido sem querer. Não é prova de autenticidade.
- Quem abre um link trata o conteúdo como entrada de terceiros:
  - link de até 16 KiB e JSON de até 64 KiB descomprimido, com a leitura parando no limite (contra bomba de compressão);
  - `format` e `formatVersion` conferidos;
  - só os campos que a visualização mostra são lidos, cada um com o tipo conferido, e o resto é descartado;
  - textos de até 256 caracteres, listas limitadas;
  - contagens (núcleos, threads, slots) precisam ser inteiras, e todo número tem teto (clocks, bytes, vazão do bench);
  - um bench de versão futura ou malformado só some da visualização, e o resto do relatório abre;
  - chaves como `__proto__` são ignoradas, porque só campos conhecidos são lidos para objetos novos;
  - nada renderizado como HTML.

## Comparação do bench

- Na aba Bench, o cartão **Comparação** aceita um link colado como base, ao lado das execuções do histórico e das CPUs de referência. O link é lido localmente, sem acessar a internet, e aparece com o selo "Autodeclarado, não verificado".
- A comparação é a mesma da v0.4 (`compareBench` em `src/shared/bench/compare.ts`): por carga e modo, com resumo pela média geométrica, e avisa quando as versões do bench diferem.
- Não existe ranking agregado: isso exigiria um backend, com custo, LGPD e moderação.

## Página `/r/` da landing page

A página que abre o link fica na landing page, em `site/app/pages/r.vue` (`/r/` e `/en/r/`). O link do app usa `/r/`; a troca de idioma no cabeçalho leva o mesmo link para `/en/r/`.

- **Mesmo código do app:** a página importa `openReportLink` e `describeReport` de `src/shared/share/` (por `site/app/utils/report-viewer.ts`), com os mesmos limites e a mesma validação. Os rótulos das linhas vêm das traduções do app (`share.json` e `bench.json`). Por isso os módulos de `src/shared/` que a página usa só têm imports relativos, sem `@/`.
- **Só no navegador:** a página é pré-renderizada vazia; o fragmento é lido depois de montar, e também quando ele muda.
- **Só texto:** todo valor do link é interpolado como texto, nunca `v-html`.
- **Selo "Autodeclarado, não verificado"** no topo, sempre visível.
- **Mensagens próprias** para link vazio, que não é do Inspectre, de versão mais nova, cortado, grande demais, com conteúdo inválido e navegador sem `DecompressionStream`.
- **`noindex, nofollow`**, `referrer: no-referrer`, fora do sitemap e sem link para ela no site.
- **CSP estrita por `<meta>`** (o GitHub Pages não envia cabeçalhos), adicionada ao HTML na pré-renderização por `site/shared/utils/report-csp.ts`: `default-src 'none'`, `script-src 'self'` com o hash SHA-256 exato de cada script inline do Nuxt (sem `unsafe-inline` nem `unsafe-eval`), `connect-src 'self'` (o Nuxt pode ler o próprio payload), `base-uri`, `form-action` e `object-src` em `'none'`. Os estilos usam `'unsafe-inline'`, porque o Nuxt UI escreve estilos inline e estilo não executa código.
- Não há campo "comparar com outro link" na página; a comparação continua na aba Bench do app.

## Pendências

- Se IDs PCI, dados da tela e a hora exata devem sair do link é uma decisão sobre o formato da exportação, em `relatorio-json.md`.

## Código

| Arquivo                                              | Papel                                                               |
| ---------------------------------------------------- | ------------------------------------------------------------------- |
| `src/shared/share/codec.ts`                          | link: compressão, base64url, limites                                |
| `src/shared/share/share.ts`                          | escolha de seções sobre o `buildReport` e leitura segura de um link |
| `src/shared/share/view.ts`                           | abre o link e monta a versão legível                                |
| `src/composables/useShareReport.ts`                  | estado do painel (reusa `collectReportData` da exportação)          |
| `src/components/features/share/`                     | painel e visualização                                               |
| `src/components/features/bench/BenchCompareCard.vue` | comparação do bench, com o link colado como base                    |
| `site/app/pages/r.vue`                               | página que abre o link no navegador                                 |
