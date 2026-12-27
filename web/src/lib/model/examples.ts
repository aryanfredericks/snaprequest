// `[[examples]]` of a request file (ADR-038).
import type { CoreResponse, ExampleSpec, KvTable } from "../api/types";
import { rawText } from "../api/types";

/** Response headers that describe one transfer rather than the content. */
const TRANSFER_HEADERS = new Set([
  "content-length",
  "content-encoding",
  "transfer-encoding",
  "connection",
  "keep-alive",
  "date",
  "set-cookie",
]);

/** A name not in `taken`: `base`, then `base-2`, `base-3`, … */
export function uniqueName(base: string, taken: string[]): string {
  if (!taken.includes(base)) return base;
  let n = 2;
  while (taken.includes(`${base}-${n}`)) n++;
  return `${base}-${n}`;
}

/** An example holding a received response: its status, content headers and (decoded) body. */
export function exampleFromResponse(resp: CoreResponse, taken: string[]): ExampleSpec {
  const headers: KvTable = {};
  for (const h of resp.headers) {
    if (TRANSFER_HEADERS.has(h.name.toLowerCase())) continue;
    const prev = headers[h.name];
    headers[h.name] = prev === undefined ? h.value : [...(Array.isArray(prev) ? prev : [prev]), h.value] as string[];
  }
  const out: ExampleSpec = { name: uniqueName(resp.status === 200 ? "ok" : `status-${resp.status}`, taken) };
  if (resp.status !== 200) out.status = resp.status;
  if (Object.keys(headers).length) out.headers = headers;
  const body = rawText(resp.body);
  if (body) out.body = body;
  return out;
}

/** Drops empty optional fields so saved files stay minimal. */
export function cleanExample(e: ExampleSpec): ExampleSpec {
  const out: ExampleSpec = { name: e.name };
  if (e.description) out.description = e.description;
  if (e.status !== undefined && e.status !== 200) out.status = e.status;
  if (e.headers && Object.keys(e.headers).length) out.headers = e.headers;
  if (e.body_file) out.body_file = e.body_file;
  else if (e.body) out.body = e.body;
  if (e.delay_ms) out.delay_ms = e.delay_ms;
  const m = e.match;
  if (m && (m.path || m.query || m.headers)) out.match = m;
  return out;
}
