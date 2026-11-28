export type InspectreErrorPayload = {
  code: string;
  details?: unknown;
};

export function normalizeError(err: unknown): InspectreErrorPayload {
  if (err && typeof err === 'object' && 'code' in err) {
    const e = err as { code: unknown; details?: unknown };
    return {
      code: typeof e.code === 'string' ? e.code : 'internal',
      details: e.details,
    };
  }
  return {
    code: 'internal',
    details: err instanceof Error ? err.message : String(err),
  };
}
