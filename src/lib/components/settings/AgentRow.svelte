<script lang="ts" module>
  import { formatArgs, parseArgs } from "$lib/logic/args";
  import { parseLevels } from "$lib/logic/agents";
  import type { AgentProfile } from "$lib/types";

  export type Row = AgentProfile & {
    argsLine: string;
    instrLine: string;
    levelsLine: string;
  };

  export const toRow = (a: AgentProfile): Row => ({
    ...a,
    argsLine: formatArgs(a.args),
    instrLine: a.instructionsArgs ? formatArgs(a.instructionsArgs) : "",
    levelsLine: a.efforts.join(", "),
  });

  export function fromRow({
    argsLine,
    instrLine,
    levelsLine,
    ...a
  }: Row): AgentProfile {
    const efforts = parseLevels(levelsLine);
    return {
      ...a,
      args: parseArgs(argsLine),
      instructionsArgs: instrLine.trim() ? parseArgs(instrLine) : null,
      model: a.model?.trim() || null,
      efforts,
      defaultEffort:
        a.defaultEffort && efforts.includes(a.defaultEffort)
          ? a.defaultEffort
          : (efforts[0] ?? null),
      disabledEfforts: a.disabledEfforts.filter((e) => efforts.includes(e)),
      useFor: a.useFor.trim(),
    };
  }
</script>

<script lang="ts">
  import type { Provider } from "$lib/types";
  import AgentSwitches from "./AgentSwitches.svelte";

  let { row = $bindable(), onremove }: { row: Row; onremove: () => void } =
    $props();
  const providers: Provider[] = ["claude", "antigravity", "codex", "custom"];
  let levels = $derived(parseLevels(row.levelsLine));
</script>

<div class="agent" class:off={!row.enabled} style="--agent-color: {row.color}">
  <AgentSwitches
    label={row.label || row.id}
    bind:enabled={row.enabled}
    {levels}
    bind:disabledEfforts={row.disabledEfforts}
  />
  <label>Id <input bind:value={row.id} /></label>
  <label>Label <input bind:value={row.label} /></label>
  <label>
    Provider
    <select bind:value={row.provider}>
      {#each providers as p (p)}<option value={p}>{p}</option>{/each}
    </select>
  </label>
  <label>
    Model <input bind:value={row.model} placeholder="e.g. sonnet" />
  </label>
  <label>Color <input type="color" bind:value={row.color} /></label>
  <label class="span3">
    Levels <input bind:value={row.levelsLine} placeholder="low, medium, high" />
  </label>
  <label class="span2">
    Default level
    <select bind:value={row.defaultEffort} disabled={levels.length === 0}>
      {#each levels as l (l)}<option value={l}>{l}</option>{/each}
    </select>
  </label>
  <label class="wide">
    Use for <input
      bind:value={row.useFor}
      placeholder="What the orchestrator should give this agent"
    />
  </label>
  <label class="wide">Command <input bind:value={row.command} /></label>
  <label class="wide">Args <input bind:value={row.argsLine} /></label>
  <label class="wide">
    Instruction args <input bind:value={row.instrLine} />
  </label>
  <button class="danger" onclick={onremove}>Remove</button>
</div>

<style>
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
    transition: opacity 0.15s;
  }
  .agent.off {
    opacity: 0.55;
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
  .span3 {
    grid-column: span 3;
  }
  .span2 {
    grid-column: span 2;
  }
  input[type="color"] {
    height: 30px;
    padding: 2px;
  }
</style>
