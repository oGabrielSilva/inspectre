import table from '../../../data/bench-reference.json';

import type { ReferenceEntry, ReferenceTable } from './reference';

// O teste `reference.test.ts` garante que o arquivo versionado é válido.
export const REFERENCE_ENTRIES: readonly ReferenceEntry[] = (table as ReferenceTable).entries;
