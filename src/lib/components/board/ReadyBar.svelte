<script lang="ts">
  import type { TaskState } from "$lib/logic/board";
  import { readyNow } from "$lib/logic/tree";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import type { Plan } from "$lib/types";

  let {
    plan,
    states,
    onpick,
  }: {
    plan: Plan;
    states: Record<number, TaskState>;
    onpick: (id: number) => void;
  } = $props();

  let ready = $derived(readyNow(plan, states));
  const names: Record<string, string> = {
    claude: "Claude",
    antigravity: "Antigravity",
    codex: "Codex",
    custom: "Other",
  };
</script>

<div class="bar">
  <strong>
    {ready.length
      ? `Ready now: ${ready.length}`
      : plan.status === "draft"
        ? "Draft plan"
        : "Nothing ready to start"}
  </strong>
  {#each ready as s (s.id)}
    <button class="chip" onclick={() => onpick(s.id)} title={s.title}>
      #{s.id}
      {s.title}
    </button>
  {/each}
  <span class="spacer"></span>
  {#each ps.usage.filter((u) => u.running > 0 || u.provider === "claude" || u.provider === "antigravity") as u (u.provider)}
    <span
      class="usage"
      class:full={u.running >= u.limit}
      title="Running tasks / parallel limit"
    >
      {names[u.provider]}
      {u.running}/{u.limit}
    </span>
  {/each}
</div>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
  }
  strong {
    margin-right: 4px;
  }
  .chip {
    max-width: 240px;
    padding: 3px 10px;
    border-radius: 999px;
    font-size: 12px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    border-color: var(--state-ready);
  }
  .spacer {
    flex: 1;
  }
  .usage {
    font-size: 11px;
    padding: 2px 8px;
    border-radius: 999px;
    background: var(--bg-selected);
    font-variant-numeric: tabular-nums;
  }
  .usage.full {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
</style>
