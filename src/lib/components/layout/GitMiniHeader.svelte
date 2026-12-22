<script lang="ts">
  import type { CountDot } from "$lib/logic/gitMini";

  let {
    dots,
    cleaned,
    view,
    onchange,
  }: {
    dots: CountDot[];
    cleaned: string[];
    view: "graph" | "tree";
    onchange: (view: "graph" | "tree") => void;
  } = $props();
</script>

<header class="head">
  <div class="counts">
    {#each dots as d (d.key)}
      <span class="count" title={d.title}>
        <span class="dot" style:background={d.color}></span>
        {d.count}
      </span>
    {/each}
  </div>
  <div class="right">
    {#if cleaned.length}
      <span
        class="cleaned"
        title={`Removed ${cleaned.length} merged step branch${cleaned.length === 1 ? "" : "es"}:\n${cleaned.join("\n")}`}
      >
        <svg width="11" height="11" viewBox="0 0 12 12" aria-hidden="true">
          <path
            d="M2.5 3.5 H9.5 M4.5 3.5 V2 H7.5 V3.5 M3.5 3.5 L4 10 H8 L8.5 3.5"
          />
        </svg>
        {cleaned.length}
      </span>
    {/if}
    <div class="switch" role="group" aria-label="Mini-Git view">
      <button
        type="button"
        class:on={view === "graph"}
        title="Graph view"
        aria-label="Graph view"
        aria-pressed={view === "graph"}
        onclick={() => onchange("graph")}
      >
        <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
          <path d="M3.5 3.8 V8.2 M8.5 6.3 Q8.5 9.5 4.8 9.5" />
          <circle cx="3.5" cy="2.5" r="1.3" />
          <circle cx="3.5" cy="9.5" r="1.3" />
          <circle cx="8.5" cy="5" r="1.3" />
        </svg>
      </button>
      <button
        type="button"
        class:on={view === "tree"}
        title="Tree view"
        aria-label="Tree view"
        aria-pressed={view === "tree"}
        onclick={() => onchange("tree")}
      >
        <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true">
          <path d="M3 2 V9.5 H9 M3 5.5 H9" />
        </svg>
      </button>
    </div>
  </div>
</header>

<style>
  .head,
  .counts,
  .right {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .counts {
    flex: 1;
    min-width: 0;
    flex-wrap: wrap;
    gap: 7px;
  }
  .right {
    flex: none;
    margin-left: auto;
  }
  .count,
  .cleaned {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    font-size: 11px;
    line-height: 1;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex: none;
  }
  .cleaned {
    gap: 2px;
  }
  .cleaned svg,
  .switch svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .switch {
    display: inline-flex;
    padding: 1px;
    gap: 1px;
    background: var(--input-bg);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }
  .switch button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: none;
    background: transparent;
    color: var(--text-muted);
    padding: 2px 4px;
    border-radius: 4px;
  }
  .switch button:hover {
    background: var(--bg-hover);
    color: var(--text);
  }
  .switch button.on {
    background: var(--bg-selected);
    color: var(--text);
  }
</style>
