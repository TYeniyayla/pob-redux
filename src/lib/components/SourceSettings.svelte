<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { m } from "$lib/paraglide/messages";
  import { sourceMessage } from "$lib/source-context";
  let hosts = $state<string[]>([]);
  let host = $state("");
  let error = $state("");
  let busy = $state(false);
  onMount(() => { void invoke<string[]>("source_hosts").then((h) => hosts = h).catch((e) => error = sourceMessage(e)); });
  async function set(value: string, enabled: boolean) {
    busy = true;
    error = "";
    try { hosts = await invoke<string[]>("source_host_set", { host: value.trim(), enabled }); host = ""; }
    catch (e) { error = sourceMessage(e); }
    finally { busy = false; }
  }
</script>

<section>
  <h2 class="label">{m.source_settings()}</h2>
  <p class="dim">{m.source_settings_hint()}</p>
  <form onsubmit={(e) => { e.preventDefault(); void set(host, true); }}>
    <input class="input" bind:value={host} placeholder="guides.example.org" aria-label={m.source_host()} maxlength="253" disabled={busy} />
    <button class="btn sm" disabled={busy || !host.trim()}>{m.source_allow()}</button>
  </form>
  {#each hosts as value (value)}
    <div class="host"><span>{value}</span><button class="btn sm ghost" disabled={busy} onclick={() => set(value, false)}>{m.source_revoke()}</button></div>
  {/each}
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  section { margin: 18px 0; font-size: 12px; }
  form, .host { display: flex; gap: 8px; align-items: center; margin-top: 6px; }
  .host { justify-content: space-between; }
  .input { flex: 1; }
</style>
