/**
 * Padrão dos nomes de campo que identificam a máquina, a peça física, a rede
 * ou a sessão (o horário de boot permite correlacionar relatórios da mesma
 * máquina). A comparação ignora maiúsculas e vale em qualquer profundidade, para
 * que campos novos (`chassisSerial`, `systemUuid`, `MAC`...) já saiam
 * ocultos. Um teste lê os tipos gerados e falha se um campo suspeito escapar.
 */
const IDENTIFIER_PATTERN =
  /serial|uuid|guid|host_?name|^mac$|mac_?addr|ip_?addr|asset_?tag|processor_?id|imei|fingerprint|boot_?time|uptime/i;

export function isIdentifierKey(key: string): boolean {
  return IDENTIFIER_PATTERN.test(key);
}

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
      if (isIdentifierKey(key)) {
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
