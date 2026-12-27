<script lang="ts">
  // The `[[examples]]` of a request file: responses `snapreq mock` serves (ADR-038).
  import type { CoreResponse, ExampleSpec, KvTable } from "../api/types";
  import { rowsFromTable, rowsToTable } from "../model/draft";
  import { cleanExample, exampleFromResponse, uniqueName } from "../model/examples";
  import CodeEditor from "./CodeEditor.svelte";
  import JsonField from "./JsonField.svelte";
  import KeyValueEditor from "./KeyValueEditor.svelte";

  interface Props {
    examples: ExampleSpec[] | undefined;
    onchange: (examples: ExampleSpec[] | undefined) => void;
    /** The tab's latest response, offered as a new example. */
    response: CoreResponse | null;
  }
  let { examples, onchange, response }: Props = $props();

  const list = $derived(examples ?? []);
  const names = $derived(list.map((e) => e.name));

  function update(next: ExampleSpec[]) {
    onchange(next.length ? next.map(cleanExample) : undefined);
  }

  function set(i: number, patch: Partial<ExampleSpec>) {
    update(list.map((e, j) => (j === i ? { ...e, ...patch } : e)));
  }

  function headerValue(h: KvTable | undefined, name: string): string {
    const key = Object.keys(h ?? {}).find((k) => k.toLowerCase() === name);
    const v = key ? h![key] : undefined;
    return typeof v === "string" ? v : "";
  }

  function lang(e: ExampleSpec) {
    const type = headerValue(e.headers, "content-type");
    if (type.includes("json") || (!type && /^\s*[[{]/.test(e.body ?? ""))) return "json" as const;
    if (type.includes("xml")) return "xml" as const;
    if (type.includes("html")) return "html" as const;
    return "text" as const;
  }
</script>

<div class="examples">
  <p class="muted small">
    <code>snapreq mock</code> answers this request's method and path with these responses. Clients choose one with
    <code>Prefer: example=NAME</code> or <code>Prefer: code=404</code>; otherwise the first whose conditions hold, then the
    first without conditions. Bodies are sent as written (placeholders are not resolved).
  </p>
  {#each list as e, i (i)}
    <fieldset class="example">
      <legend class="sr-only">Example {e.name}</legend>
      <div class="head">
        <input value={e.name} aria-label="Example name" placeholder="name" onchange={(ev) => set(i, { name: ev.currentTarget.value.trim() })} />
        <label>
          Status
          <input type="number" min="100" max="599" value={e.status ?? 200} aria-label="Example status {e.name}" onchange={(ev) => set(i, { status: Number(ev.currentTarget.value) || 200 })} />
        </label>
        <label>
          Delay ms
          <input type="number" min="0" value={e.delay_ms ?? 0} aria-label="Example delay {e.name}" onchange={(ev) => set(i, { delay_ms: Math.max(0, Number(ev.currentTarget.value) || 0) })} />
        </label>
        <button type="button" class="icon" title="Remove example" aria-label="Remove example {e.name}" onclick={() => update(list.filter((_, j) => j !== i))}>✕</button>
      </div>
      <KeyValueEditor
        bind:rows={() => rowsFromTable(e.headers), (rows) => set(i, { headers: rowsToTable(rows) })}
        label="Example headers {e.name}"
        namePlaceholder="header"
      />
      {#if e.body_file}
        <p class="muted small">Body read from <code>{e.body_file}</code>; edit that file.</p>
      {:else}
        <CodeEditor value={e.body ?? ""} lang={lang(e)} label="Example body {e.name}" placeholder={'{ "id": 1 }'} onchange={(v) => set(i, { body: v })} />
      {/if}
      <details>
        <summary>Conditions</summary>
        <JsonField
          value={e.match}
          label="Example conditions {e.name}"
          placeholder={'{ "path": { "id": "7" }, "query": { "lang": "de" }, "headers": { "X-Tenant": "acme" } }'}
          onchange={(v) => set(i, { match: v as ExampleSpec["match"] })}
        />
      </details>
    </fieldset>
  {/each}
  <div class="actions">
    <button type="button" onclick={() => update([...list, { name: uniqueName(list.length ? `example-${list.length + 1}` : "ok", names) }])}>+ Example</button>
    <button
      type="button"
      disabled={!response}
      title={response ? `Save the ${response.status} response as an example` : "Send the request first"}
      onclick={() => response && update([...list, exampleFromResponse(response, names)])}
    >
      + From last response
    </button>
  </div>
</div>

<style>
  .examples {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }
  .example {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 0.5rem;
    margin: 0;
  }
  .head {
    display: flex;
    gap: 0.6rem;
    align-items: center;
    font-size: 0.85rem;
  }
  .head > input {
    flex: 1;
  }
  .head label {
    display: flex;
    gap: 0.3rem;
    align-items: center;
  }
  .head input[type="number"] {
    width: 5.5rem;
  }
  .actions {
    display: flex;
    gap: 0.5rem;
  }
  summary {
    cursor: pointer;
    font-size: 0.85rem;
  }
</style>
