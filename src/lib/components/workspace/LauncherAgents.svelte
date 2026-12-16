<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { agentSubtitle } from "$lib/logic/agents";
  import type { AgentProfile } from "$lib/types";

  let {
    agents,
    selected = $bindable(),
  }: { agents: AgentProfile[]; selected: string | null } = $props();
</script>

<div class="agents" role="radiogroup" aria-label="Program">
  {#each agents as a (a.id)}
    <button
      role="radio"
      aria-checked={selected === a.id}
      class:on={selected === a.id}
      style="--agent-color: {a.color}"
      onclick={() => (selected = a.id)}
    >
      <strong>{a.label}</strong>
      <small>{agentSubtitle(a)}</small>
    </button>
  {/each}
  <button
    role="radio"
    aria-checked={selected === null}
    class:on={selected === null}
    style="--agent-color: var(--text-muted)"
    onclick={() => (selected = null)}
  >
    <strong><Icon name="terminal" size={14} /> PowerShell</strong>
    <small>Plain shell</small>
  </button>
</div>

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
