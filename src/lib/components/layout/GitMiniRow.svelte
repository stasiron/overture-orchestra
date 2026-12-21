<script lang="ts">
  import SummaryLine from "$lib/components/SummaryLine.svelte";
  import type { MiniNode, MiniRow } from "$lib/logic/gitMiniGraph";
  import { summaryDisplay } from "$lib/logic/summary";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import GitMiniNode from "./GitMiniNode.svelte";

  let { row, onopen }: { row: MiniRow; onopen: () => void } = $props();

  const viewOf = (n: MiniNode) =>
    n.branch && n.head ? summariesStore.byKey(n.branch, n.head) : undefined;
  const tipOf = (n: MiniNode) => {
    const d = summaryDisplay(viewOf(n));
    return d.kind === "none" ? n.title : `${n.title}\n${d.title}`;
  };
  let summaries = $derived(
    row.nodes
      .map((n) => ({ n, view: viewOf(n) }))
      .filter(({ view }) => summaryDisplay(view).kind !== "none"),
  );
</script>

<div class="row">
  <span class="label" title={row.key === "other" ? "Other branches" : row.key}>
    {row.label}
  </span>
  <div class="track">
    <svg class="stem" viewBox="0 0 7 14" aria-hidden="true">
      <path d="M1 0 V5 Q1 7 3 7 H7" />
    </svg>
    <div class="nodes">
      {#each row.nodes as n (n.key)}
        <GitMiniNode node={n} tip={tipOf(n)} {onopen} />
      {/each}
    </div>
    {#if row.more > 0}
      <button
        type="button"
        class="more"
        title={`${row.more} more in Git`}
        onclick={onopen}
      >
        +{row.more}
      </button>
    {/if}
  </div>
  {#each summaries as { n, view } (n.key)}
    <SummaryLine
      {view}
      prefix={n.step !== undefined ? `#${n.step}` : n.branch}
    />
  {/each}
</div>

<style>
  .row {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  .label {
    font-size: 11px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .track,
  .nodes {
    display: flex;
    align-items: center;
  }
  .stem {
    width: 7px;
    height: 14px;
    flex: none;
    fill: none;
    stroke: var(--dep-line);
    stroke-width: 1.5;
  }
  .nodes {
    position: relative;
    gap: 3px;
  }
  .nodes::before {
    content: "";
    position: absolute;
    inset: 6px 7px auto 0;
    height: 1.5px;
    background: var(--dep-line);
  }
  .more {
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 10px;
    padding: 0 3px;
    margin-left: 2px;
  }
  .more:hover {
    background: var(--bg-elevated);
    color: var(--text);
  }
</style>
