<script lang="ts">
  import { configStore as store } from "$lib/stores/config.svelte";
  import AgentRow, { fromRow, toRow, type Row } from "./AgentRow.svelte";

  let rows = $state<Row[]>((store.config?.agents ?? []).map(toRow));
  let error = $state<string | null>(null);
  let saved = $state(false);

  function addAgent() {
    rows.push(
      toRow({
        id: `agent-${rows.length + 1}`,
        label: "New agent",
        provider: "custom",
        command: "",
        args: ["{prompt}"],
        instructionsArgs: null,
        color: "#8D6E63",
        model: null,
        efforts: [],
        defaultEffort: null,
        useFor: "",
        enabled: true,
        disabledEfforts: [],
      }),
    );
  }

  async function save() {
    if (!store.config) return;
    error = null;
    saved = false;
    try {
      await store.save({ ...store.config, agents: rows.map(fromRow) });
      saved = true;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<section>
  <p class="hint">
    Args use <code>{"{prompt}"}</code> for the task prompt,
    <code>{"{model}"}</code> for the model and <code>{"{effort}"}</code> for the
    level. Instruction args use
    <code>{"{file}"}</code> for the orchestrator instructions file (leave empty if
    the agent has no such option).
  </p>
  {#each rows as _, i (i)}
    <AgentRow bind:row={rows[i]} onremove={() => rows.splice(i, 1)} />
  {/each}
  <div class="actions">
    <button onclick={addAgent}>Add agent</button>
    <button onclick={save}>Save agents</button>
    {#if saved}<span class="ok">Saved</span>{/if}
  </div>
  {#if error}<p class="error">{error}</p>{/if}
</section>

<style>
  .hint {
    color: var(--text-muted);
  }
  .actions {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .ok {
    color: var(--text-muted);
  }
</style>
