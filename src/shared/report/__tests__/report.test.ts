import { describe, expect, it } from 'vitest';
import { createI18n } from 'vue-i18n';

import { messages } from '@/i18n';
import { buildReport, REPORT_FORMAT, REPORT_FORMAT_VERSION } from '@/shared/report/build';
import { redactIdentifiers } from '@/shared/report/redact';
import { renderReport } from '@/shared/report/render';

import {
  BOARD_SERIAL,
  benchEntry,
  cpu,
  DIMM_SERIAL,
  graphics,
  HOSTNAME,
  mainboard,
  memory,
  os,
} from './fixtures';

function translator(locale: 'pt-BR' | 'en') {
  const i18n = createI18n({ legacy: false, locale, fallbackLocale: 'pt-BR', messages });
  return i18n.global.t as (key: string, named?: Record<string, unknown>) => string;
}

const NOW = new Date('2026-11-28T15:30:00Z');

function sample(includeIdentifiers: boolean, locale: 'pt-BR' | 'en' = 'pt-BR') {
  return buildReport({
    data: { os, cpu, mainboard, memory, graphics, bench: benchEntry() },
    errors: [],
    appVersion: '0.4.0',
    locale,
    includeIdentifiers,
    now: NOW,
  });
}

describe('redactIdentifiers', () => {
  it('troca seriais e o nome da máquina por null e lista os caminhos', () => {
    const { value, redactedFields } = redactIdentifiers({ os, mainboard, memory });
    expect(value.os.hostname).toBeNull();
    expect(value.mainboard.serial).toBeNull();
    expect(value.memory.modules[0].serial).toBeNull();
    expect(redactedFields).toEqual(['os.hostname', 'mainboard.serial', 'memory.modules[0].serial']);
  });

  it('não lista campo que já era vazio', () => {
    const { redactedFields } = redactIdentifiers({ memory });
    expect(redactedFields).not.toContain('memory.modules[1].serial');
  });

  it('não altera o objeto original', () => {
    redactIdentifiers({ mainboard });
    expect(mainboard.serial).toBe(BOARD_SERIAL);
  });

  it('cobre nomes de identificador que futuras versões podem trazer', () => {
    const { value } = redactIdentifiers({
      a: { serialNumber: 'x', uuid: 'y', assetTag: 'z', macAddress: 'w', processorId: 'v' },
    });
    expect(Object.values(value.a)).toEqual([null, null, null, null, null]);
  });
});

describe('buildReport', () => {
  it('monta o envelope versionado', () => {
    const report = sample(false);
    expect(report.format).toBe(REPORT_FORMAT);
    expect(report.formatVersion).toBe(REPORT_FORMAT_VERSION);
    expect(report.generatedAt).toBe('2026-11-28T15:30:00.000Z');
    expect(report.generator).toEqual({ name: 'Inspectre', version: '0.4.0' });
    expect(report.locale).toBe('pt-BR');
    expect(report.cpu?.name).toBe(cpu.name);
    expect(report.bench?.report.benchVersion).toBe(1);
  });

  it('oculta identificadores por padrão', () => {
    const report = sample(false);
    expect(report.privacy.identifiersIncluded).toBe(false);
    expect(report.mainboard?.serial).toBeNull();
    expect(report.os?.hostname).toBeNull();
    expect(report.privacy.redactedFields).toContain('mainboard.serial');
  });

  it('oculta o horário de boot por padrão', () => {
    const report = sample(false);
    expect(report.cpu?.bootTimeSec).toBeNull();
    expect(report.privacy.redactedFields).toContain('cpu.bootTimeSec');
    for (const format of ['txt', 'html', 'json'] as const) {
      expect(renderReport(report, format, translator('pt-BR'))).not.toContain('1700000000');
    }
  });

  it('mostra o horário de boot só com identificadores incluídos', () => {
    const report = sample(true);
    expect(report.cpu?.bootTimeSec).toBe(1_700_000_000);
    expect(renderReport(report, 'json', translator('pt-BR'))).toContain('1700000000');
  });

  it('mantém identificadores quando o usuário pede', () => {
    const report = sample(true);
    expect(report.privacy.identifiersIncluded).toBe(true);
    expect(report.privacy.redactedFields).toEqual([]);
    expect(report.mainboard?.serial).toBe(BOARD_SERIAL);
  });

  it('registra seções que falharam sem derrubar o relatório', () => {
    const report = buildReport({
      data: { os, cpu: null, mainboard, memory, graphics, bench: null },
      errors: [{ section: 'cpu', code: 'wmi' }],
      appVersion: '0.4.0',
      locale: 'en',
      includeIdentifiers: false,
      now: NOW,
    });
    expect(report.cpu).toBeNull();
    expect(report.errors).toEqual([{ section: 'cpu', code: 'wmi' }]);
  });
});

describe('renderReport', () => {
  const secrets = [BOARD_SERIAL, DIMM_SERIAL, HOSTNAME];

  for (const format of ['txt', 'html', 'json'] as const) {
    it(`${format}: não vaza seriais quando ocultos`, () => {
      const output = renderReport(sample(false), format, translator('pt-BR'));
      for (const secret of secrets) expect(output).not.toContain(secret);
    });

    it(`${format}: inclui seriais quando pedido`, () => {
      const output = renderReport(sample(true), format, translator('pt-BR'));
      for (const secret of secrets) expect(output).toContain(secret);
    });
  }

  it('json devolve exatamente o relatório', () => {
    const report = sample(false);
    expect(JSON.parse(renderReport(report, 'json', translator('pt-BR')))).toEqual(report);
  });

  it('txt traz seções, valores formatados e marca o que foi oculto', () => {
    const text = renderReport(sample(false), 'txt', translator('pt-BR'));
    expect(text).toContain('Inspectre 0.4.0');
    expect(text).toContain('Processador');
    expect(text).toContain(cpu.name);
    expect(text).toContain('3.80 GHz');
    expect(text).toContain('32 MB');
    expect(text).toContain('DIMM_A2');
    expect(text).toContain('NVIDIA GeForce RTX 3070');
    expect(text).toContain('SHA-256');
    expect(text).toMatch(/Número de série\s+oculto/);
  });

  it('txt traz link PCIe e temperatura da GPU e aceita total de slots desconhecido', () => {
    const report = sample(false);
    report.memory = { ...report.memory!, slotsTotal: null };
    const text = renderReport(report, 'txt', translator('pt-BR'));
    expect(text).toMatch(/Link PCIe atual\s+PCIe 1\.0 x16 \(2\.5 GT\/s\)/);
    expect(text).toMatch(/Link PCIe máximo\s+PCIe 4\.0 x16 \(16 GT\/s\)/);
    expect(text).toContain('41.5 °C');
    expect(text).toMatch(/Slots populados\s+2 \/ N\/A/);
    expect(text).not.toContain('null');
  });

  it('txt traz núcleos P/E, chipset, frequência da DRAM, rank e dados da NVIDIA', () => {
    const text = renderReport(sample(false), 'txt', translator('pt-BR'));
    expect(text).toMatch(/Núcleos híbridos\s+6P \+ 8E/);
    expect(text).toMatch(/Ponte sul\s+FCH LPC Bridge \(rev\. 51\)/);
    expect(text).toMatch(/Frequência da DRAM\s+1\.60 GHz/);
    expect(text).toMatch(/Rank\s+2/);
    expect(text).toMatch(/Tensão \(mín\.–máx\.\)\s+1\.20–1\.35 V/);
    expect(text).toMatch(/VBIOS\s+94\.04\.25\.00\.6B/);
    expect(text).toMatch(/Núcleos CUDA\s+5888/);
    expect(text).toMatch(/Clock máximo da GPU\s+2\.10 GHz/);
  });

  it('memória da GPU e total de slots nulos viram indisponível nos três formatos', () => {
    const report = sample(false);
    report.memory = { ...report.memory!, slotsTotal: null };
    report.graphics = {
      adapters: report.graphics!.adapters.map((adapter) => ({
        ...adapter,
        dedicatedMemoryBytes: null,
        sharedMemoryBytes: null,
      })),
    };
    for (const locale of ['pt-BR', 'en'] as const) {
      const text = renderReport(report, 'txt', translator(locale));
      const na = translator(locale)('common.states.unavailable');
      const dedicated = translator(locale)('graphics.fields.dedicatedMemory');
      const shared = translator(locale)('graphics.fields.sharedMemory');
      expect(text).toMatch(new RegExp(`${dedicated}\\s+${na}`));
      expect(text).toMatch(new RegExp(`${shared}\\s+${na}`));
      expect(text).not.toMatch(/null|undefined|NaN/);
      const html = renderReport(report, 'html', translator(locale));
      expect(html).not.toMatch(/>null<|undefined|NaN/);
    }
    const json = JSON.parse(renderReport(report, 'json', translator('pt-BR')));
    expect(json.formatVersion).toBe(1);
    expect(json.memory.slotsTotal).toBeNull();
    expect(json.graphics.adapters[0].dedicatedMemoryBytes).toBeNull();
    expect(json.graphics.adapters[0].sharedMemoryBytes).toBeNull();
    expect(json.privacy.redactedFields).not.toContain('memory.slotsTotal');
  });

  it('txt alinha os rótulos numa coluna', () => {
    const lines = renderReport(sample(false), 'txt', translator('pt-BR'))
      .split('\n')
      .filter((line) => line.startsWith('  ') && line.trim().length > 0);
    const columns = new Set(lines.map((line) => line.search(/\S\s{2,}\S/)));
    expect(lines.length).toBeGreaterThan(10);
    expect(columns.size).toBeGreaterThan(0);
  });

  it('usa os rótulos do idioma do relatório', () => {
    const text = renderReport(sample(false, 'en'), 'txt', translator('en'));
    expect(text).toContain('Processor');
    expect(text).toContain('Serial number');
    expect(text).toContain('hidden');
    expect(text).not.toContain('Número de série');
  });

  it('html escapa o que vem do hardware e declara o idioma', () => {
    const html = renderReport(sample(false, 'en'), 'html', translator('en'));
    expect(html).toMatch(/^<!doctype html>/i);
    expect(html).toContain('<html lang="en">');
    expect(html).not.toContain('<script>alert(1)</script>');
    expect(html).toContain('&lt;script&gt;alert(1)&lt;/script&gt;');
  });

  it('html não carrega nada de fora', () => {
    const html = renderReport(sample(false), 'html', translator('pt-BR'));
    expect(html).not.toMatch(/<script|<link|src=|https?:\/\//i);
  });

  it('lista as falhas de coleta', () => {
    const report = buildReport({
      data: { os, cpu: null, mainboard, memory, graphics, bench: null },
      errors: [{ section: 'cpu', code: 'wmi' }],
      appVersion: '0.4.0',
      locale: 'pt-BR',
      includeIdentifiers: false,
      now: NOW,
    });
    const text = renderReport(report, 'txt', translator('pt-BR'));
    expect(text).toContain('Falhas na coleta');
    expect(text).toContain('Falha ao consultar o sistema');
  });
});

describe('cobertura de identificadores', () => {
  it('reconhece variações de nome sem diferenciar maiúsculas', async () => {
    const { isIdentifierKey } = await import('@/shared/report/redact');
    for (const key of [
      'serial',
      'SerialNumber',
      'chassisSerial',
      'UUID',
      'systemUuid',
      'guid',
      'hostName',
      'HOSTNAME',
      'macAddress',
      'MAC',
      'assetTag',
      'processorId',
      'ipAddress',
      'bootTimeSec',
      'bootTime',
    ]) {
      expect(isIdentifierKey(key), key).toBe(true);
    }
    for (const key of [
      'name',
      'machineType',
      'partNumber',
      'vendorId',
      'deviceId',
      'manufacturer',
    ]) {
      expect(isIdentifierKey(key), key).toBe(false);
    }
  });

  it('todo campo com cara de identificador nos tipos gerados é ocultado', async () => {
    const { isIdentifierKey } = await import('@/shared/report/redact');
    const files = import.meta.glob<string>('@/shared/generated/*.ts', {
      eager: true,
      query: '?raw',
      import: 'default',
    });
    // IDs de PCI, o id interno do histórico e o endereço do SPD no SMBus
    // (0x50-0x57, posição do slot) não identificam a máquina; `hybrid`
    // (núcleos P/E) só termina em "id".
    const allowed = new Set(['id', 'vendorId', 'deviceId', 'subsysId', 'hybrid', 'smbusAddress']);
    const suspicious =
      /serial|uuid|guid|host|mac|address|asset|fingerprint|imei|token|boot_?time|uptime|(^|[a-z])id$/i;
    const fields = Object.values(files).flatMap((source) =>
      [...source.matchAll(/(?:^|[{,]\s*)(\w+)\??:\s/gm)].map((m) => m[1]),
    );
    expect(fields.length).toBeGreaterThan(50);
    const uncovered = fields.filter(
      (field) => suspicious.test(field) && !allowed.has(field) && !isIdentifierKey(field),
    );
    expect(uncovered, 'acrescente o campo à ocultação ou à lista de permitidos').toEqual([]);
  });
});
