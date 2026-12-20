<script lang="ts">
  import { NODE_COLORS, nodeGlyph } from "$lib/logic/gitMini";
  import type { MiniRow } from "$lib/logic/gitMiniGraph";

  let { row, onopen }: { row: MiniRow; onopen: () => void } = $props();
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
        <button
          type="button"
          class="node"
          class:hollow={n.state === "ready" || n.state === "blocked"}
          class:running={n.running}
          style:--c={NODE_COLORS[n.state]}
          title={n.title}
          aria-label={n.title}
          onclick={onopen}
        >
          {nodeGlyph(n)}
        </button>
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
  .node {
    position: relative;
    z-index: 1;
    width: 14px;
    height: 14px;
    padding: 0;
    border-radius: 50%;
    border: 1.5px solid var(--c);
    background: var(--c);
    color: var(--accent-text);
    font-size: 8.5px;
    font-weight: 700;
    line-height: 1;
    letter-spacing: -0.04em;
    display: grid;
    place-items: center;
    flex: none;
    transition: transform 0.12s ease;
  }
  .node:hover {
    background: var(--c);
    transform: scale(1.18);
  }
  .node:focus-visible {
    outline: 1.5px solid var(--accent);
    outline-offset: 1px;
  }
  .node.hollow {
    background: var(--bg-sidebar);
    color: var(--c);
  }
  .node.hollow:hover {
    background: var(--bg-elevated);
  }
  .node.running {
    animation: mini-pulse 2s ease-in-out infinite;
  }
  @keyframes mini-pulse {
    0%,
    100% {
      box-shadow: 0 0 0 0 var(--running-glow-fade);
    }
    50% {
      box-shadow: 0 0 0 3px var(--running-glow);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .node {
      transition: none;
    }
    .node.running {
      animation: none;
      box-shadow: 0 0 0 2px var(--running-glow);
    }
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
