<script lang="ts" module>
  export interface Choice {
    /** Resolved agent id (set by the picker). */
    agentId: string | null;
    effort: string | null;
    asDefault: boolean;
  }
</script>

<script lang="ts">
  import { activeEfforts, effortFor, enabledAgents } from "$lib/logic/agents";
  import { configStore } from "$lib/stores/config.svelte";

  let { choice = $bindable() }: { choice: Choice } = $props();

  let available = $derived(enabledAgents(configStore.config));
  let orch = $derived(configStore.config?.orchestrator);
  let agent = $derived(
    available.find((a) => a.id === (choice.agentId ?? orch?.agentId)) ??
      available[0],
  );
  let levels = $derived(agent ? activeEfforts(agent) : []);
  let level = $derived(
    effortFor(
      agent ?? null,
      choice.effort ?? (agent?.id === orch?.agentId ? orch.effort : null),
    ),
  );

  // Keep the parent's choice resolved (agent and level actually used).
  $effect(() => {
    const id = agent?.id ?? null;
    if (choice.agentId !== id || choice.effort !== level) {
      choice.agentId = id;
      choice.effort = level;
    }
  });

  function pickAgent(id: string) {
    choice.agentId = id;
    choice.effort = null;
  }
</script>

<div class="pick">
  <label>
    Agent
    <select
      value={agent?.id}
      onchange={(e) => pickAgent(e.currentTarget.value)}
    >
      {#each available as a (a.id)}<option value={a.id}>
          {a.label}
        </option>{/each}
    </select>
  </label>
  {#if agent && levels.length > 0}
    <label>
      Level
      <select
        value={level}
        onchange={(e) => (choice.effort = e.currentTarget.value)}
      >
        {#each levels as l (l)}<option value={l}>{l}</option>{/each}
      </select>
    </label>
  {/if}
  <label class="check">
    <input type="checkbox" bind:checked={choice.asDefault} />
    Use as default
  </label>
</div>

<style>
  .pick {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 12px;
  }
  .pick label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    color: var(--text-muted);
  }
  .pick .check {
    flex-direction: row;
    align-items: center;
  }
</style>
