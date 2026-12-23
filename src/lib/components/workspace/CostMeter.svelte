<script lang="ts">
  import { promptCost } from "$lib/logic/usage";
  import type { UsageReport } from "$lib/types";

  let { report }: { report: UsageReport } = $props();

  let last = $derived(promptCost(report));
  const usd = (n: number) => `$${n.toFixed(2)}`;
  let title = $derived(
    "Cost of this session" +
      (last === null ? "" : " · its last prompt") +
      ". An estimate at API prices; a subscription is not charged this." +
      (report.apiMs
        ? ` Agent time: ${(report.apiMs / 60000).toFixed(1)} min.`
        : ""),
  );
</script>

{#if report.costUsd != null}
  <span class="cost" {title}>
    {usd(report.costUsd)}{#if last !== null}&nbsp;· last {usd(last)}{/if}
  </span>
{/if}

<style>
  .cost {
    font-size: 11px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
</style>
