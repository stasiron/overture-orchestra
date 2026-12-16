<script lang="ts">
  import { leftPct, level, resetText } from "$lib/logic/usage";
  import type { Limit } from "$lib/types";

  let {
    label,
    limit,
    now,
    unknown = "not known yet",
  }: {
    label: string;
    limit: Limit | null;
    now: number;
    unknown?: string;
  } = $props();

  const R = 15;
  const C = 2 * Math.PI * R;

  let left = $derived(leftPct(limit?.usedPct));
  let title = $derived(
    left === null
      ? `${label}: ${unknown}`
      : `${label}: ${left}% left` +
          (resetText(limit?.resetsAtMs ?? null, now)
            ? `, ${resetText(limit?.resetsAtMs ?? null, now)}`
            : ""),
  );
</script>

<div class="ring {left === null ? 'unknown' : level(left)}" {title}>
  <svg viewBox="0 0 38 38" width="38" height="38" aria-hidden="true">
    <circle class="track" cx="19" cy="19" r={R} />
    <circle
      class="value"
      cx="19"
      cy="19"
      r={R}
      stroke-dasharray={C}
      stroke-dashoffset={C * (1 - (left ?? 0) / 100)}
    />
  </svg>
  <span class="pct">{left === null ? "–" : `${left}%`}</span>
  <span class="label">{label}</span>
</div>

<style>
  .ring {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
  }
  circle {
    fill: none;
    stroke-width: 3.5;
  }
  .track {
    stroke: var(--meter-track);
  }
  .value {
    stroke: var(--meter-ok);
    stroke-linecap: round;
    transform: rotate(-90deg);
    transform-origin: 50% 50%;
    transition: stroke-dashoffset 0.4s;
  }
  .low .value {
    stroke: var(--meter-low);
  }
  .critical .value {
    stroke: var(--meter-critical);
  }
  .pct {
    position: absolute;
    top: 11px;
    width: 38px;
    text-align: center;
    font-size: 10px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .unknown .pct {
    color: var(--text-muted);
  }
  .label {
    font-size: 10px;
    color: var(--text-muted);
  }
</style>
