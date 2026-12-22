<script lang="ts">
  import { dotTooltip } from "$lib/logic/gitMini";
  import type { MiniCommitGraph, MiniDot } from "$lib/logic/miniCommitGraph";
  import { summaryDisplay } from "$lib/logic/summary";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import type { RepoSnapshot } from "$lib/types";

  let {
    graph,
    snapshot,
    onopen,
  }: {
    graph: MiniCommitGraph;
    snapshot: RepoSnapshot | undefined;
    onopen: (branch?: string) => void;
  } = $props();

  const pickBranch = (refs: string[]): string | undefined =>
    refs.length
      ? (refs.find((r) => r !== snapshot?.defaultBranch) ?? refs[0])
      : undefined;

  function tipOf(dot: MiniDot): string {
    const summaries: string[] = [];
    for (const ref of dot.refs) {
      const b = snapshot?.branches.find((x) => x.name === ref);
      const d = summaryDisplay(summariesStore.of(b));
      if (d.kind !== "none") summaries.push(d.title);
    }
    return dotTooltip(dot.refs, dot.title, summaries);
  }

  function onKey(e: KeyboardEvent, refs: string[]) {
    if (e.key === "Enter" || e.key === " ") {
      e.preventDefault();
      onopen(pickBranch(refs));
    }
  }
</script>

{#if graph.dots.length}
  <div class="wrap">
    <svg width={graph.width} height={graph.height}>
      {#each graph.paths as p, i (i)}
        <path d={p.d} style="stroke: var(--lane-{p.color})" />
      {/each}
      {#each graph.dots as d, i (i)}
        {@const tip = tipOf(d)}
        <g
          class="node"
          role="button"
          tabindex="0"
          aria-label={tip}
          onclick={() => onopen(pickBranch(d.refs))}
          onkeydown={(e) => onKey(e, d.refs)}
        >
          <title>{tip}</title>
          <circle class="hit" cx={d.x} cy={d.y} r="8" />
          <circle
            class="dot"
            class:merge={d.merge}
            cx={d.x}
            cy={d.y}
            r={d.tip ? 4.5 : 3}
            style:--c="var(--lane-{d.color})"
          />
        </g>
      {/each}
    </svg>
  </div>
{:else}
  <p class="empty">No commits</p>
{/if}

<style>
  .wrap {
    overflow: auto;
    max-height: 240px;
    padding: 0 2px;
  }
  svg {
    display: block;
  }
  path {
    fill: none;
    stroke-width: 1.8;
    stroke-linecap: round;
  }
  .node {
    cursor: pointer;
    outline: none;
  }
  .hit {
    fill: transparent;
  }
  .dot {
    fill: var(--c);
    stroke: var(--bg-sidebar);
    stroke-width: 1.6;
    transition: filter 0.12s ease;
  }
  .dot.merge {
    fill: var(--bg-sidebar);
    stroke: var(--c);
    stroke-width: 1.8;
  }
  .node:hover .dot {
    filter: brightness(1.2);
  }
  .node:focus-visible .dot {
    stroke: var(--accent);
    stroke-width: 2;
  }
  .empty {
    margin: 0;
    font-size: 11px;
    color: var(--text-muted);
  }
  @media (prefers-reduced-motion: reduce) {
    .dot {
      transition: none;
    }
  }
</style>
