import { describe, expect, it } from 'vitest';

import table from '../../../../data/bench-reference.json';
import { referenceSummary, validateReferenceTable } from '@/shared/bench/reference';

function validEntry(overrides: Record<string, unknown> = {}) {
  return {
    id: 'amd-ryzen-7-5800x-win11-1',
    cpu: 'AMD Ryzen 7 5800X 8-Core Processor',
    cores: 8,
    threads: 16,
    os: 'Windows 11 Pro 24H2',
    appVersion: '0.4.0',
    benchVersion: 1,
    durationSecs: 3,
    results: {
      sha256: { single: 2.1e9, multi: 17e9 },
      aes256: { single: 1.1e9, multi: 9e9 },
      prime: { single: 5e8, multi: 4.1e9 },
    },
    source: {
      kind: 'contribution',
      contributor: 'alguem',
      url: 'https://github.com/oGabrielSilva/inspectre/issues/1',
      measuredAt: '2026-11-28',
    },
    ...overrides,
  };
}

describe('tabela de referência do repositório', () => {
  it('é válida', () => {
    expect(validateReferenceTable(table)).toEqual([]);
  });
});

describe('validateReferenceTable', () => {
  it('aceita uma entrada completa', () => {
    expect(validateReferenceTable({ schemaVersion: 1, entries: [validEntry()] })).toEqual([]);
  });

  it('recusa versão de esquema desconhecida', () => {
    expect(validateReferenceTable({ schemaVersion: 2, entries: [] })).not.toEqual([]);
  });

  it('exige a origem de cada medição', () => {
    const errors = validateReferenceTable({
      schemaVersion: 1,
      entries: [validEntry({ source: undefined })],
    });
    expect(errors.join('\n')).toMatch(/source/);
  });

  it('exige link para a issue ou PR quando é contribuição', () => {
    const entry = validEntry();
    entry.source = { ...entry.source, url: undefined as unknown as string };
    expect(validateReferenceTable({ schemaVersion: 1, entries: [entry] }).join()).toMatch(/url/);
  });

  it('recusa link fora do repositório do projeto', () => {
    const entry = validEntry();
    entry.source = { ...entry.source, url: 'https://exemplo.com/x' };
    expect(validateReferenceTable({ schemaVersion: 1, entries: [entry] }).join()).toMatch(/url/);
  });

  it('exige link de commit ou PR nas medições do mantenedor', () => {
    const semLink = validEntry();
    semLink.source = { kind: 'maintainer', measuredAt: '2026-11-28' } as typeof semLink.source;
    expect(validateReferenceTable({ schemaVersion: 1, entries: [semLink] }).join()).toMatch(
      /source\.url/,
    );

    const issue = validEntry();
    issue.source = {
      kind: 'maintainer',
      url: 'https://github.com/oGabrielSilva/inspectre/issues/3',
      measuredAt: '2026-11-28',
    } as typeof issue.source;
    expect(validateReferenceTable({ schemaVersion: 1, entries: [issue] }).join()).toMatch(
      /source\.url/,
    );

    for (const url of [
      'https://github.com/oGabrielSilva/inspectre/pull/12',
      'https://github.com/oGabrielSilva/inspectre/commit/502389bc63d9dea5f23fc0e84c450732a0b2f810',
      'https://github.com/oGabrielSilva/inspectre/commit/502389b',
    ]) {
      const ok = validEntry();
      ok.source = { kind: 'maintainer', url, measuredAt: '2026-11-28' } as typeof ok.source;
      expect(validateReferenceTable({ schemaVersion: 1, entries: [ok] }), url).toEqual([]);
    }
  });

  it('recusa números que não são vazões positivas', () => {
    const entry = validEntry();
    entry.results = { ...entry.results, aes256: { single: 0, multi: Number.NaN } };
    const errors = validateReferenceTable({ schemaVersion: 1, entries: [entry] });
    expect(errors.length).toBeGreaterThanOrEqual(2);
  });

  it('recusa carga faltando', () => {
    const entry = validEntry();
    const results: Partial<typeof entry.results> = { ...entry.results };
    delete results.prime;
    entry.results = results as typeof entry.results;
    expect(validateReferenceTable({ schemaVersion: 1, entries: [entry] }).join()).toMatch(/prime/);
  });

  it('recusa ids repetidos e datas inválidas', () => {
    const a = validEntry();
    const b = validEntry();
    b.source = { ...b.source, measuredAt: '28/11/2026' };
    const errors = validateReferenceTable({ schemaVersion: 1, entries: [a, b] });
    expect(errors.join()).toMatch(/id/);
    expect(errors.join()).toMatch(/measuredAt/);
  });

  it('recusa threads menor que núcleos', () => {
    const errors = validateReferenceTable({
      schemaVersion: 1,
      entries: [validEntry({ cores: 8, threads: 4 })],
    });
    expect(errors.join()).toMatch(/threads/);
  });
});

describe('referenceSummary', () => {
  it('vira um resumo comparável com o histórico', () => {
    const summary = referenceSummary(validEntry() as never);
    expect(summary.benchVersion).toBe(1);
    expect(summary.results.aes256).toEqual({ single: 1.1e9, multi: 9e9 });
  });
});
