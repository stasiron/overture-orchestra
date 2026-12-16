<script lang="ts">
  import { curve, edges, type Box } from "$lib/logic/lines";
  import type { Plan } from "$lib/types";

  let {
    plan,
    container,
    lit,
  }: {
    plan: Plan;
    container: HTMLElement | undefined;
    /** Highlighted steps (null = none selected). */
    lit: Set<number> | null;
  } = $props();

  let paths = $state<{ key: string; d: string; on: boolean }[]>([]);
  let size = $state({ w: 0, h: 0 });

  function measure() {
    if (!container) return;
    const base = container.getBoundingClientRect();
    const box = (id: number): Box | null => {
      const el = container?.querySelector(`[data-step="${id}"]`);
      if (!el || !container) return null;
      const r = el.getBoundingClientRect();
      const x = r.left - base.left + container.scrollLeft;
      return {
        x,
        y: r.top - base.top + container.scrollTop,
        w: r.width,
        h: r.height,
      };
    };
    paths = edges(plan).flatMap(([a, b]) => {
      const from = box(a);
      const to = box(b);
      if (!from || !to) return [];
      return [
        {
          key: `${a}-${b}`,
          d: curve(from, to),
          on: !!lit && lit.has(a) && lit.has(b),
        },
      ];
    });
    size = { w: container.scrollWidth, h: container.scrollHeight };
  }

  // Cards move when the plan, the selection (expanded card) or the window size changes.
  $effect(() => {
    void plan;
    void lit;
    if (!container) return;
    const ro = new ResizeObserver(() => measure());
    ro.observe(container);
    container.querySelectorAll("[data-step]").forEach((el) => ro.observe(el));
    const frame = requestAnimationFrame(measure);
    return () => {
      ro.disconnect();
      cancelAnimationFrame(frame);
    };
  });
</script>

<svg
  class="lines"
  class:focus={!!lit}
  width={size.w}
  height={size.h}
  aria-hidden="true"
>
  <defs>
    <marker
      id="dep-arrow"
      viewBox="0 0 6 6"
      refX="5"
      refY="3"
      markerWidth="6"
      markerHeight="6"
      orient="auto"
    >
      <path d="M0,0 L6,3 L0,6 z" />
    </marker>
  </defs>
  {#each paths as p (p.key)}
    <path d={p.d} class:on={p.on} marker-end="url(#dep-arrow)" />
  {/each}
</svg>

<style>
  .lines {
    position: absolute;
    left: 0;
    top: 0;
    pointer-events: none;
    overflow: visible;
  }
  path {
    fill: none;
    stroke: var(--dep-line);
    stroke-width: 1.5;
  }
  marker path {
    fill: var(--dep-line);
    stroke: none;
  }
  .focus path:not(.on) {
    opacity: 0.25;
  }
  path.on {
    stroke: var(--dep-line-on);
    stroke-width: 2;
  }
</style>
