<script lang="ts">
  import { m, pluginHost, externalBuild, openUrl, sourceMessage, type BuildSource, type SourcePreview } from "$lib/plugin-api";
  import { filterBuilds, manualBuild } from "./catalogue";
  let { source }: { source: string } = $props();
  const host = pluginHost("external-builds");
  let builds = $state<BuildSource[]>([]);
  let query = $state("");
  let manual = $state("");
  let error = $state("");
  let notice = $state("");
  let busy = $state(false);
  let selected = $state<BuildSource | null>(null);
  let preview = $state<SourcePreview | null>(null);
  let variants = $state<{ id: string; name: string }[]>([]);
  let variant = $state("");
  let pastedCode = $state("");
  let inspected = $state("");
  let loaded = $state(false);
  let lastLoad = 0;
  let seq = 0;
  const manualAllowed = $derived(["maxroll", "mobalytics", "ninja"].includes(source));
  const fingerprint = $derived(JSON.stringify([selected?.buildUrl, variant, pastedCode.trim()]));
  const ready = $derived(!!preview?.payload && inspected === fingerprint);
  const shown = $derived(filterBuilds(builds, query));
  $effect(() => { source; seq++; builds = []; selected = null; preview = null; variants = []; variant = ""; pastedCode = ""; error = ""; notice = ""; loaded = false; query = ""; manual = ""; lastLoad = 0; });
  async function load() {
    if (busy || Date.now() - lastLoad < 60_000) return;
    busy = true;
    lastLoad = Date.now();
    const request = ++seq;
    error = "";
    try {
      const result = await host.invoke<{ builds: BuildSource[]; snapshot?: boolean; unavailable?: string }>("catalogue", { source });
      if (request === seq) {
        builds = result.builds; loaded = true;
        notice = result.snapshot ? `${m.external_builds_snapshot()} ${sourceMessage(result.unavailable)}` : result.unavailable ? sourceMessage(result.unavailable) : "";
      }
    } catch (e) { if (request === seq) error = sourceMessage(e); }
    finally { busy = false; }
  }
  function select(b: BuildSource) { selected = b; preview = null; variants = []; variant = ""; pastedCode = ""; error = ""; inspected = ""; }
  function chooseManual() {
    try { select(manualBuild(source, manual)); }
    catch (e) { error = sourceMessage(e); }
  }
  async function browserCode() {
    return pastedCode.trim() || (source === "poe2brain" ? await host.invoke<string>("export", { url: selected!.buildUrl }) : undefined);
  }
  async function read() {
    if (!selected || busy) return;
    const b = selected;
    const key = fingerprint;
    const request = ++seq;
    busy = true; error = ""; preview = null; inspected = "";
    try {
      const p = await externalBuild.preview(b, await browserCode(), variant || undefined);
      if (request === seq && selected === b && key === fingerprint) {
        variants = p.variants ?? [];
        preview = p; inspected = key;
      }
    } catch (e) { if (request === seq) error = sourceMessage(e); }
    finally { busy = false; }
  }
  async function importBuild() {
    if (!selected || !preview || busy || !ready) return;
    busy = true; error = "";
    try { await externalBuild.import(selected, preview); }
    catch (e) { error = sourceMessage(e); }
    finally { busy = false; }
  }
</script>

<div class="catalogue">
  {#if source !== "ninja"}
  <div class="toolbar">
    <button class="btn sm" disabled={busy} onclick={load}>{busy ? m.external_builds_loading() : m.external_builds_load()}</button>
    <input class="input" bind:value={query} placeholder={m.external_builds_filter()} aria-label={m.external_builds_filter()} />
  </div>
  {:else}
    <button class="btn sm" onclick={() => openUrl("https://poe.ninja/poe2/builds")}>poe.ninja ↗</button>
  {/if}
  <p class="dim">{source === "ninja" ? m.external_builds_ninja_hint() : manualAllowed ? m.external_builds_guides_hint() : source === "poe2brain" ? m.external_builds_brain_hint() : source === "quantrik" ? m.external_builds_archive_hint() : m.external_builds_pohx_hint()}</p>
  {#if manualAllowed}
    <form class="toolbar" onsubmit={(e) => { e.preventDefault(); chooseManual(); }}>
      <input class="input" bind:value={manual} aria-label={m.external_builds_manual()} placeholder={m.external_builds_manual()} disabled={busy} />
      <button class="btn sm" disabled={busy || !manual.trim()}>{m.external_builds_select()}</button>
    </form>
  {/if}
  {#if notice}<p role="status">{notice}</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  <div class="columns" class:handoff={source === "ninja"}>
    {#if source !== "ninja"}
    <div class="list">
      {#each shown as b (b.buildUrl)}
        <button class="row" class:on={selected === b} disabled={busy} onclick={() => select(b)}><span>{b.title}</span><small>{b.author}</small></button>
      {/each}
      {#if loaded && shown.length === 0}<p class="dim">{m.external_builds_no_results()}</p>{/if}
    </div>
    {/if}
    <div class="detail">
      {#if selected}
        <strong>{selected.title}</strong>
        <p>{selected.author}</p>
        <p class="dim">{selected.catalogue}</p>
        <div class="actions">
          <button class="btn sm" onclick={() => openUrl(selected!.url)}>{m.external_builds_original()}</button>
          {#if selected.url !== selected.buildUrl}<button class="btn sm" onclick={() => openUrl(selected!.buildUrl)}>{m.external_builds_export_page()}</button>{/if}
          <button class="btn sm" disabled={busy || (source === "ninja" && !pastedCode.trim())} onclick={read}>{m.external_builds_preview()}</button>
          <button class="btn sm primary" disabled={busy || !ready} onclick={importBuild}>{m.external_builds_import()}</button>
        </div>
        <p class="dim">{m.external_builds_import_hint()}</p>
        {#if variants.length}
          <label>{m.external_builds_variant()}
            <select class="select" bind:value={variant} disabled={busy}>
              <option value="">{m.external_builds_choose_variant()}</option>
              {#each variants as v (v.id)}<option value={v.id}>{v.name.startsWith("Variant ") ? `${m.external_builds_variant()} ${v.name.slice(8)}` : v.name}</option>{/each}
            </select>
          </label>
        {/if}
        <details open={source === "ninja"}>
          <summary>{m.external_builds_browser_code()}</summary>
          <textarea class="textarea" rows="3" bind:value={pastedCode} disabled={busy} aria-label={m.external_builds_browser_code()} placeholder={m.external_builds_browser_hint()}></textarea>
        </details>
        {#if preview && inspected === fingerprint}
          {#if preview.kind === "build_variants"}<p>{m.external_builds_choose_variant()}</p>
          {:else}
            <p>{m.external_builds_source_values()}</p>
            {#if preview.character}
              <dl>
                {#each Object.entries(preview.character) as [key, value]}
                  {#if ["name", "level", "className", "ascendClassName"].includes(key) && value != null}
                    <dt>{key === "level" ? m.external_builds_level() : key === "className" ? m.external_builds_class() : key === "ascendClassName" ? m.external_builds_ascendancy() : m.external_builds_title()}</dt><dd>{value}</dd>
                  {/if}
                {/each}
              </dl>
            {/if}
            {#if preview.skills?.length}<p><strong>{m.external_builds_skills()}</strong>: {preview.skills.join(", ")}</p>{/if}
            {#each preview.trees ?? [] as tree}<p>{m.external_builds_tree()}: {tree.version}{tree.keystones.length ? ` · ${tree.keystones.join(", ")}` : ""}</p>{/each}
            {#if preview.kind === "planner_export"}<p>{m.external_builds_planner_summary({ passives: preview.passive_count ?? 0, skills: preview.skill_count ?? 0 })}</p>{/if}
          {/if}
        {/if}
      {/if}
    </div>
  </div>
</div>

<style>
  .catalogue { padding: 12px; min-height: 0; overflow: auto; font-size: 12px; }
  .toolbar, .actions { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .toolbar .input { flex: 1; }
  .columns { display: grid; grid-template-columns: minmax(220px, 1fr) minmax(280px, 1fr); gap: 16px; }
  .row { display: flex; flex-direction: column; text-align: left; gap: 4px; padding: 10px; width: 100%; border-bottom: 1px solid var(--border); }
  .row.on { background: var(--bg-hover); }
  .detail p { overflow-wrap: anywhere; }
  .columns.handoff { grid-template-columns: 1fr; }
  .detail { min-width: 0; overflow-wrap: anywhere; }
  .list { max-height: 58vh; overflow-y: auto; }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 4px 12px; }
  dd { margin: 0; }
  textarea { width: 100%; }
  @media (max-width: 720px) { .columns { grid-template-columns: 1fr; } }
</style>
