import { describe, expect, it } from 'vitest';

import { PAWNIO_INSTALL_COMMAND, PAWNIO_UNINSTALL_COMMAND } from '@/shared/pawnio';

describe('comandos do PawnIO', () => {
  it('instala e remove pelo ID exato do pacote oficial no winget', () => {
    expect(PAWNIO_INSTALL_COMMAND).toBe('winget install --id namazso.PawnIO --exact');
    expect(PAWNIO_UNINSTALL_COMMAND).toBe('winget uninstall --id namazso.PawnIO --exact');
  });
});
