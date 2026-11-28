# Módulos do PawnIO

O `build.rs` embute no binário os módulos oficiais assinados que estiverem nesta pasta:

| Arquivo           | Uso                                       |
| ----------------- | ----------------------------------------- |
| `IntelMSR.bin`    | temperatura, VID e razão base (Intel)     |
| `AMDFamily17.bin` | Tctl, VID, P-state 0 e UMC pelo SMN (Zen) |
| `SmbusI801.bin`   | SPD pelo SMBus do PCH Intel               |
| `SmbusPIIX4.bin`  | SPD pelo SMBus do FCH AMD                 |

Um arquivo que faltar vira "módulo ausente" na seção correspondente. O app compila e roda do mesmo jeito.

Origem: o release oficial de [namazso/PawnIO.Modules](https://github.com/namazso/PawnIO.Modules/releases), um zip com os `.bin` assinados. Os módulos são LGPL-2.1, e o binário assinado pode ser redistribuído. O driver oficial só carrega módulos assinados pela chave do autor, então um `.bin` alterado ou de outra origem é recusado pelo próprio driver.

Ao atualizar os arquivos, registre a versão e o SHA-256 de cada um aqui.
