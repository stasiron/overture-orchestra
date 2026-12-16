<script lang="ts">
  import { leftPct, level, tokens } from "$lib/logic/usage";
  import type { UsageReport } from "$lib/types";

  let { report }: { report: UsageReport } = $props();

  let left = $derived(leftPct(report.contextUsedPct));
  let title = $derived(
    left === null
      ? ""
      : `Context: ${left}% left` +
          (report.contextSize
            ? ` of ${tokens(report.contextSize)} tokens`
            : ""),
  );
</script>

{#if left !== null}
  <span class="meter {level(left)}" {title}>
    <span class="bar"><span class="fill" style="width: {left}%"></span></span>
    {left}%
  </span>
{/if}

<style>
  .meter {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }
  .bar {
    width: 42px;
    height: 5px;
    border-radius: 3px;
    background: var(--meter-track);
    overflow: hidden;
  }
  .fill {
    display: block;
    height: 100%;
    background: var(--meter-ok);
  }
  .low .fill {
    background: var(--meter-low);
  }
  .critical .fill {
    background: var(--meter-critical);
  }
  .critical {
    color: var(--meter-critical);
  }
</style>
