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

Os `.bin` **não vão para o git** (`.gitignore` desta pasta). Para desenvolver, baixe o release e copie os quatro arquivos para cá. Versão usada nos testes locais: `release_0_2_12.zip` (0.2.12, SHA-256 do zip `09698897ce19b92f1043a2e322cfcf0b1fe823e0b576971b178a65244fb0af9d`).

| Arquivo           | SHA-256                                                            |
| ----------------- | ------------------------------------------------------------------ |
| `IntelMSR.bin`    | `30a5a302283de1e080dfee99e686eca91d7e53e911095cb91a320fb961f1ce12` |
| `AMDFamily17.bin` | `dae74615761b78bdf064dfb3e136252ddcc6fc727d88f14738d0e5800d427a91` |
| `SmbusI801.bin`   | `a0f7d066e7efda28c0e754c1f52dbd8dc280d388ba8575b514a80cb67490530c` |
| `SmbusPIIX4.bin`  | `91f9b4b1c39e3d399ce48477a89d8f6bd3e58a2241064a4daec3a1513dff56e5` |

O pacote `namazso.PawnIO` do winget instala só o driver e o `PawnIOLib.dll`, sem módulos. Como os módulos chegam ao usuário final ainda está em aberto.
