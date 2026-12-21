<script lang="ts">
  import { NODE_COLORS, nodeGlyph } from "$lib/logic/gitMini";
  import type { MiniNode } from "$lib/logic/gitMiniGraph";

  let {
    node,
    tip,
    onopen,
  }: { node: MiniNode; tip: string; onopen: () => void } = $props();
</script>

<button
  type="button"
  class="node"
  class:hollow={node.state === "ready" || node.state === "blocked"}
  class:running={node.running}
  style:--c={NODE_COLORS[node.state]}
  title={tip}
  aria-label={node.title}
  onclick={onopen}
>
  {nodeGlyph(node)}
</button>

<style>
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
</style>
