<script lang="ts">
  import {
    distance,
    prFor,
    upstreamText,
    workText,
  } from "$lib/logic/gitLabels";
  import { configStore } from "$lib/stores/config.svelte";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import type { BranchInfo } from "$lib/types";

  let { branch: b, depth }: { branch: BranchInfo; depth: number } = $props();

  let pr = $derived(prFor(b, gs.prs));
  // The task chip takes the colour of the step's agent.
  let agentColor = $derived.by(() => {
    const step = ps.plans
      .find((p) => p.id === b.task?.planId)
      ?.steps.find((s) => s.id === b.task?.step);
    return configStore.config?.agents.find((a) => a.id === step?.agentId)
      ?.color;
  });
</script>

<button
  class="row"
  class:on={gs.selected === b.name}
  class:merged={b.mergedIntoBase}
  style="--depth: {depth}"
  title={b.lastCommit.subject}
  onclick={() => gs.select(gs.selected === b.name ? null : b.name)}
>
  <span class="name">
    {#if b.isCurrent}<span class="current" title="Checked out">●</span>{/if}
    {b.name}
  </span>
  {#if distance(b)}<span class="dist" title="Commits ahead / behind its base">
      {distance(b)}
    </span>{/if}
  {#if upstreamText(b)}<span
      class="tag"
      title="Against {b.upstream ?? 'its upstream'}"
    >
      {upstreamText(b)}
    </span>{/if}
  {#if b.task}
    <span
      class="tag task"
      style="--c: {agentColor ?? 'var(--text-muted)'}"
      title={b.task.planId}
    >
      #{b.task.step}{b.task.stepTitle ? ` ${b.task.stepTitle}` : ""}
    </span>
  {/if}
  {#if b.worktreePath}<span class="tag" title={b.worktreePath}>
      {workText(b) || "worktree"}
    </span>{/if}
  {#if b.conflict.state === "conflicts"}
    <span class="tag conflict" title={b.conflict.files.join("\n")}>
      conflict ({b.conflict.files.length})
    </span>
  {/if}
  {#each b.conflictsWith as c (c.branch)}
    <span
      class="tag conflict"
      title="Conflicts with {c.branch} once one of them is merged:&#10;{c.files.join(
        '\n',
      )}"
    >
      clashes with {c.branch}
    </span>
  {/each}
  {#if pr}<span class="tag ci {pr.checks}" title={pr.title}>
      PR #{pr.number} · CI {pr.checks}
    </span>{/if}
  {#if b.mergedIntoBase}<span class="tag done">merged</span>{/if}
</button>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    padding: 5px 10px 5px calc(10px + var(--depth) * 18px);
    border: none;
    border-radius: var(--radius);
    background: none;
    text-align: left;
    font-size: 13px;
  }
  .row:hover {
    background: var(--bg-hover);
  }
  .row.on {
    background: var(--bg-selected);
  }
  .merged .name {
    color: var(--text-muted);
  }
  .name {
    font-family: "Cascadia Mono", Consolas, monospace;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }
  .current {
    color: var(--accent);
    margin-right: 4px;
  }
  .dist {
    font-size: 11px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }
  .tag {
    flex: none;
    font-size: 11px;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--bg-elevated);
    color: var(--text-muted);
    white-space: nowrap;
  }
  .task {
    color: var(--c);
    background: color-mix(in srgb, var(--c) 14%, transparent);
    max-width: 260px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .conflict,
  .ci.failure {
    color: var(--danger);
    background: var(--danger-bg);
  }
  .ci.pending {
    color: var(--warning-text);
    background: var(--warning-bg);
  }
  .ci.success,
  .done {
    color: var(--state-done);
  }
</style>
