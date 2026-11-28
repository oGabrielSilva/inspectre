/**
 * Nomes de campo que identificam a máquina ou a peça física. A busca é por
 * nome em qualquer profundidade, para que campos novos com esses nomes (de
 * probes futuros) já saiam ocultos sem mexer aqui.
 */
export const IDENTIFIER_KEYS: ReadonlySet<string> = new Set([
  'serial',
  'serialNumber',
  'hostname',
  'uuid',
  'assetTag',
  'macAddress',
  'processorId',
]);

export type Redacted<T> = { value: T; redactedFields: string[] };

/**
 * Devolve uma cópia com todo identificador trocado por `null` e a lista dos
 * caminhos ocultados (`memory.modules[0].serial`). Campo que já era vazio
 * não entra na lista.
 */
export function redactIdentifiers<T>(input: T): Redacted<T> {
  const redactedFields: string[] = [];

  function walk(node: unknown, path: string): unknown {
    if (Array.isArray(node)) return node.map((item, index) => walk(item, `${path}[${index}]`));
    if (node === null || typeof node !== 'object') return node;
    const out: Record<string, unknown> = {};
    for (const [key, child] of Object.entries(node)) {
      const childPath = path ? `${path}.${key}` : key;
      if (IDENTIFIER_KEYS.has(key)) {
        if (child !== null && child !== undefined && child !== '') redactedFields.push(childPath);
        out[key] = null;
      } else {
        out[key] = walk(child, childPath);
      }
    }
    return out;
  }

  return { value: walk(input, '') as T, redactedFields };
}
