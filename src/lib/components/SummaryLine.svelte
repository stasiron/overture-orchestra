<script lang="ts">
  import { summaryDisplay } from "$lib/logic/summary";
  import type { SummaryView } from "$lib/types";

  let {
    view,
    prefix = "",
    wrap = false,
    canRetry = false,
    onretry,
  }: {
    view: SummaryView | undefined;
    prefix?: string;
    wrap?: boolean;
    canRetry?: boolean;
    onretry?: () => void;
  } = $props();

  let d = $derived(summaryDisplay(view));
  let showRetry = $derived(
    canRetry && !!onretry && (d.kind === "done" || d.kind === "error"),
  );
</script>

{#if d.kind !== "none"}
  <div class="sum {d.kind}" class:wrap>
    <span class="text" title={d.title}>
      {#if prefix}<b class="pre">{prefix}</b>{/if}
      {d.text}
    </span>
    {#if showRetry}
      <button
        type="button"
        class="retry"
        onclick={(e) => {
          e.stopPropagation();
          onretry?.();
        }}
      >
        Summarize again
      </button>
    {/if}
  </div>
{/if}

<style>
  .sum {
    display: flex;
    align-items: baseline;
    gap: 6px;
    min-width: 0;
    font-size: 11px;
    line-height: 1.35;
    color: var(--text-muted);
  }
  .sum.wrap {
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
    margin-top: 8px;
    padding: 7px 9px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
    font-size: 12px;
    color: var(--text);
  }
  .text {
    min-width: 0;
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .wrap .text {
    white-space: normal;
    overflow: visible;
  }
  .pre {
    font-weight: 600;
    color: var(--text);
    margin-right: 4px;
  }
  .pending .text {
    font-style: italic;
    color: var(--text-muted);
  }
  .error .text {
    color: var(--danger);
  }
  .retry {
    flex: none;
    padding: 1px 6px;
    font-size: 10px;
    color: var(--text-muted);
    background: transparent;
    border: 1px solid var(--border);
  }
  .retry:hover {
    color: var(--text);
    background: var(--bg-hover);
  }
</style>
