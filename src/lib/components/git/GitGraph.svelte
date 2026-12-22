<script lang="ts">
  import { edgePath, layoutGraph } from "$lib/logic/graphLayout";
  import { commitPanel } from "$lib/stores/commitPanel.svelte";
  import type { GraphCommit, RepoSnapshot } from "$lib/types";
  import GraphRow from "./GraphRow.svelte";

  let {
    commits,
    snapshot,
  }: { commits: GraphCommit[]; snapshot: RepoSnapshot } = $props();

  const W = 16;
  const H = 28;
  let head = $derived(
    snapshot.branches.find((b) => b.name === snapshot.defaultBranch)?.head,
  );
  let layout = $derived(layoutGraph(commits, head));
  let width = $derived(Math.max(1, layout.lanes) * W + 8);
</script>

<div class="graph" style="--row-h: {H}px; --graph-w: {width}px">
  <svg {width} height={commits.length * H + H / 2} aria-hidden="true">
    {#each layout.edges as e, i (i)}
      <path d={edgePath(e, W, H)} style="stroke: var(--lane-{e.color})" />
    {/each}
    {#each layout.nodes as n, row (n.commit.hash)}
      <circle
        cx={n.lane * W + W / 2}
        cy={row * H + H / 2}
        r={n.commit.refs.length || n.commit.remoteRefs.length ? 5 : 3.5}
        class:merge={n.commit.parents.length > 1}
        class:remote={!n.commit.refs.length && n.commit.remoteRefs.length > 0}
        style="--c: var(--lane-{n.color})"
      />
      <!-- Mouse only; the keyboard uses the subject button of the row. -->
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <circle
        class="hit"
        cx={n.lane * W + W / 2}
        cy={row * H + H / 2}
        r="9"
        onclick={() => commitPanel.toggle(n.commit.hash)}
      />
    {/each}
  </svg>
  <div class="rows">
    {#each layout.nodes as n (n.commit.hash)}
      <GraphRow node={n} now={snapshot.takenAtMs} />
    {/each}
  </div>
  {#if commits.length === 0}<p class="empty">No commits.</p>{/if}
</div>

<style>
  .graph {
    position: relative;
  }
  svg {
    position: absolute;
    left: 0;
    top: 0;
    overflow: visible;
  }
  path {
    fill: none;
    stroke-width: 2;
  }
  circle {
    fill: var(--c);
    stroke: var(--bg);
    stroke-width: 2;
  }
  circle.merge,
  circle.remote {
    fill: var(--bg);
    stroke: var(--c);
  }
  circle.hit {
    fill: transparent;
    stroke: none;
    cursor: pointer;
  }
  .rows {
    padding-left: var(--graph-w);
  }
  .empty {
    color: var(--text-muted);
  }
</style>
