<script lang="ts">
  import { onMount, tick } from "svelte";
  import { ponytailInstalled } from "$lib/api/app";
  import { sessionWrite } from "$lib/api/sessions";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { usageStore } from "$lib/stores/usage.svelte";
  import type { SessionInfo } from "$lib/types";

  let { session }: { session: SessionInfo } = $props();

  let installed = $state(false);
  let level = $derived(usageStore.bySession[session.id]?.ponytail ?? "");
  const HINT = "types the command into this terminal, press Enter to send it";

  onMount(() => {
    ponytailInstalled()
      .then((yes) => (installed = yes))
      .catch(() => {});
  });

  /** Only types the command: Enter could also accept a question the agent is asking. */
  async function type(command: string) {
    await sessionWrite(session.id, command).catch(() => {});
    sessionsStore.focusId = null;
    await tick();
    sessionsStore.focusId = session.id;
  }

  function choose(select: HTMLSelectElement) {
    const chosen = select.value;
    // The level changes when the human sends the command.
    select.value = level;
    void type(`/ponytail:ponytail ${chosen}`);
  }
</script>

{#if installed && session.provider === "claude" && session.status !== "exited"}
  <select
    aria-label="Ponytail level"
    title="Ponytail level: {HINT}"
    value={level}
    onchange={(e) => choose(e.currentTarget)}
    ondblclick={(e) => e.stopPropagation()}
  >
    <option value="" disabled hidden>ponytail</option>
    {#each ["off", "lite", "full", "ultra"] as l (l)}
      <option value={l}>ponytail: {l}</option>
    {/each}
  </select>
  <button
    title="Ponytail review of the current change: {HINT}"
    onclick={() => type("/ponytail:ponytail-review")}
    ondblclick={(e) => e.stopPropagation()}
  >
    Review
  </button>
  <button
    title="Ponytail audit of the whole repository: {HINT}"
    onclick={() => type("/ponytail:ponytail-audit")}
    ondblclick={(e) => e.stopPropagation()}
  >
    Audit
  </button>
{/if}

<style>
  select,
  button {
    padding: 1px 6px;
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
