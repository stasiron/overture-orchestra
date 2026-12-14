<script lang="ts">
  import { formatArgs, parseArgs } from "$lib/logic/args";
  import { configStore as store } from "$lib/stores/config.svelte";
  import type { AgentProfile, Provider, Tier } from "$lib/types";

  type Row = AgentProfile & { argsLine: string; instrLine: string };
  const providers: Provider[] = ["claude", "antigravity", "codex", "custom"];
  const tiers: Tier[] = ["light", "medium", "heavy"];

  const toRow = (a: AgentProfile): Row => ({
    ...a,
    argsLine: formatArgs(a.args),
    instrLine: a.instructionsArgs ? formatArgs(a.instructionsArgs) : "",
  });
  const fromRow = ({ argsLine, instrLine, ...a }: Row): AgentProfile => ({
    ...a,
    args: parseArgs(argsLine),
    instructionsArgs: instrLine.trim() ? parseArgs(instrLine) : null,
  });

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
        tier: "medium",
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
    Args use <code>{"{prompt}"}</code> for the task prompt. Instruction args use
    <code>{"{file}"}</code> for the orchestrator instructions file (leave empty if
    the agent has no such option).
  </p>
  {#each rows as r, i (i)}
    <div class="agent" style="--agent-color: {r.color}">
      <label>Id <input bind:value={r.id} /></label>
      <label>Label <input bind:value={r.label} /></label>
      <label>
        Provider
        <select bind:value={r.provider}>
          {#each providers as p}<option value={p}>{p}</option>{/each}
        </select>
      </label>
      <label>
        Tier
        <select bind:value={r.tier}>
          {#each tiers as t}<option value={t}>{t}</option>{/each}
        </select>
      </label>
      <label>Color <input type="color" bind:value={r.color} /></label>
      <label class="wide">Command <input bind:value={r.command} /></label>
      <label class="wide">Args <input bind:value={r.argsLine} /></label>
      <label class="wide">
        Instruction args <input bind:value={r.instrLine} />
      </label>
      <button class="danger" onclick={() => rows.splice(i, 1)}>Remove</button>
    </div>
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
  .agent {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 8px;
    padding: 12px;
    margin-bottom: 10px;
    border: 1px solid var(--border);
    border-left: 4px solid var(--agent-color);
    border-radius: var(--radius);
    background: var(--bg-elevated);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 12px;
    color: var(--text-muted);
  }
  .wide {
    grid-column: span 5;
  }
  input[type="color"] {
    height: 30px;
    padding: 2px;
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
