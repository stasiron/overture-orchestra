<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { activeEfforts, agentSubtitle, effortFor } from "$lib/logic/agents";
  import type { AgentProfile } from "$lib/types";

  let {
    agents,
    selected = $bindable(),
    effort = $bindable(),
    otherSelected = false,
    onselect,
  }: {
    agents: AgentProfile[];
    selected: string | null;
    effort: string | null;
    otherSelected?: boolean;
    onselect?: (id: string | null) => void;
  } = $props();

  let agent = $derived(agents.find((a) => a.id === selected) ?? null);
  let levels = $derived(agent ? activeEfforts(agent) : []);
  let level = $derived(effortFor(agent, effort));

  function pick(id: string | null) {
    selected = id;
    onselect?.(id);
  }
</script>

<div class="agents" role="radiogroup" aria-label="Program">
  {#each agents as a (a.id)}
    <button
      type="button"
      role="radio"
      aria-checked={selected === a.id && !otherSelected}
      class:on={selected === a.id && !otherSelected}
      style="--agent-color: {a.color}"
      onclick={() => pick(a.id)}
    >
      <strong>{a.label}</strong>
      <small>{agentSubtitle(a, a.id === selected ? level : null)}</small>
    </button>
  {/each}
  <button
    type="button"
    role="radio"
    aria-checked={selected === null && !otherSelected}
    class:on={selected === null && !otherSelected}
    style="--agent-color: var(--text-muted)"
    onclick={() => pick(null)}
  >
    <strong><Icon name="terminal" size={14} /> PowerShell</strong>
    <small>Plain shell</small>
  </button>
</div>
{#if agent && levels.length > 0}
  <div class="levels" role="radiogroup" aria-label="Level">
    {#each levels as l (l)}
      <button
        type="button"
        role="radio"
        aria-checked={level === l}
        class:on={level === l}
        style="--agent-color: {agent.color}"
        onclick={() => (effort = l)}
      >
        {l}
      </button>
    {/each}
  </div>
{/if}

<style>
  .agents {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
  }
  button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: left;
    padding: 10px 12px;
    border-radius: var(--radius);
    border-left: 3px solid var(--agent-color);
    background: var(--bg-elevated);
  }
  button.on {
    background: color-mix(in srgb, var(--agent-color) 16%, var(--bg-elevated));
    border-color: var(--agent-color);
  }
  .levels {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 8px;
  }
  .levels button {
    padding: 4px 12px;
    border-radius: 999px;
    border-left-width: 1px;
  }
  strong {
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  small {
    color: var(--text-muted);
    font-size: 11px;
  }
</style>
