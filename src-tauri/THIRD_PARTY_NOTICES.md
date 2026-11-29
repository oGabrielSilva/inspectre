# Avisos de terceiros

## PawnIO.Modules

Os instaladores Windows x64 do Inspectre trazem, embutidos no executável, quatro módulos oficiais assinados do [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules), versão 0.2.12, de namazso:

- `IntelMSR.bin`
- `AMDFamily17.bin`
- `SmbusI801.bin`
- `SmbusPIIX4.bin`

Os módulos são distribuídos sob a GNU Lesser General Public License, versão 2.1. O texto completo está em `licenses/LGPL-2.1.txt`. O código-fonte correspondente (os `.p` e o `include/`) está anexado a cada release do Inspectre como `PawnIO.Modules-0.2.12-source.zip`, e também no repositório acima, na tag `0.2.12`: https://github.com/namazso/PawnIO.Modules/tree/0.2.12

O Inspectre não altera os módulos. Eles só são usados no modo avançado, que vem desligado, e só com o driver PawnIO que o próprio usuário instalou (`winget install --id namazso.PawnIO --exact`). O driver não vem com o Inspectre.
