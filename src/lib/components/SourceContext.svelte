<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { chat } from "$lib/state/chat.svelte";
  import { sourceMessage } from "$lib/source-context";
  import { m } from "$lib/paraglide/messages";
  let open = $state(false);
  let url = $state("");
  let text = $state("");
  let error = $state("");
  async function add() {
    error = "";
    try {
      const result = await invoke("source_read", { source: url.trim(), pageText: text });
      chat.input += `${chat.input ? "\n\n" : ""}${m.source_context_label()}\n${JSON.stringify(result)}`;
      url = ""; text = ""; open = false;
    } catch (e) { error = sourceMessage(e); }
  }
</script>

<details bind:open>
  <summary>{m.source_context()}</summary>
  <p class="dim">{m.source_context_hint()}</p>
  <input class="input" bind:value={url} placeholder="https://poe.ninja/…" aria-label={m.source_context_url()} disabled={chat.busy} />
  <textarea class="textarea" rows="3" maxlength="65536" bind:value={text} aria-label={m.source_context_text()} disabled={chat.busy}></textarea>
  <button class="btn sm" onclick={add} disabled={chat.busy || !url.trim() || !text.trim()}>{m.source_context_add()}</button>
  {#if error}<p role="alert">{error}</p>{/if}
</details>

<style>
  details { font-size: 11px; padding: 5px 8px; }
  summary { cursor: pointer; color: var(--text-2); }
  .input, .textarea { width: 100%; margin-bottom: 5px; box-sizing: border-box; }
</style>
