<script lang="ts">
  import {
    OWN_LABEL,
    formatValue,
    linePath,
    reading,
    type Metric,
  } from "$lib/logic/monitor";
  import type { UsageSample } from "$lib/types-monitor";

  let { metric, samples }: { metric: Metric; samples: UsageSample[] } =
    $props();

  const W = 300;
  const H = 80;
  let last = $derived(samples.at(-1));
  let now = $derived(reading(metric, last));
  let top = $derived(formatValue(last ? metric.max(last) : null, metric.unit));
</script>

<figure>
  <figcaption>
    <strong>{metric.label}</strong>
    <span><i class="total"></i>Computer {now.total}</span>
    <span title={OWN_LABEL}><i class="own"></i>2O {now.own}</span>
  </figcaption>
  <span class="axis">{top}</span>
  <svg
    viewBox="0 0 {W} {H}"
    preserveAspectRatio="none"
    role="img"
    aria-label="{now.tip}. Last 5 minutes."
  >
    <path class="total" d={linePath(samples, metric.total, metric.max, W, H)} />
    <path class="own" d={linePath(samples, metric.own, metric.max, W, H)} />
  </svg>
  <span class="axis foot"><span>0 · 5 min ago</span><span>now</span></span>
</figure>

<style>
  figure {
    margin: 0;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    min-width: 0;
  }
  figcaption {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 12px;
    font-size: 12px;
  }
  strong {
    margin-right: auto;
  }
  i {
    display: inline-block;
    width: 14px;
    margin-right: 5px;
    vertical-align: middle;
    border-top: 2px solid var(--usage-rest);
  }
  i.own {
    border-top: 2px dashed var(--usage-own);
  }
  .axis {
    display: block;
    font-size: 11px;
    color: var(--text-muted);
  }
  .foot {
    display: flex;
    justify-content: space-between;
  }
  svg {
    display: block;
    width: 100%;
    height: 80px;
    overflow: visible;
    border-top: 1px solid var(--border);
    border-bottom: 1px solid var(--border);
  }
  path {
    fill: none;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
    vector-effect: non-scaling-stroke;
  }
  path.total {
    stroke: var(--usage-rest);
  }
  path.own {
    stroke: var(--usage-own);
    stroke-dasharray: 5 4;
  }
</style>
