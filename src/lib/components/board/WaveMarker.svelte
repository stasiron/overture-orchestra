<script lang="ts">
  import type { MarkerState } from "$lib/logic/markers";
  import type { PlanMarker } from "$lib/types";

  let {
    marker,
    state,
    layout = "vertical",
  }: {
    marker: PlanMarker;
    state: MarkerState;
    layout?: "vertical" | "banner";
  } = $props();

  let label = $derived(
    `Marker after wave ${marker.afterWave} (${state}): ${marker.text}`,
  );
</script>

{#if layout === "banner"}
  <div
    class="banner"
    data-color={marker.color}
    data-state={state}
    role="status"
    title={marker.text}
  >
    <span class="dot" aria-hidden="true"></span>
    <span class="text">{marker.text}</span>
  </div>
{:else}
  <aside
    class="strip"
    data-color={marker.color}
    data-state={state}
    aria-label={label}
    title={marker.text}
  >
    {#if state === "passed"}<span class="check" aria-hidden="true">✓</span>{/if}
    <span class="text">{marker.text}</span>
  </aside>
{/if}

<style>
  [data-color="red"] {
    --m-color: var(--marker-red);
    --m-bg: var(--marker-red-bg);
    --m-glow: var(--marker-red-glow);
  }
  [data-color="yellow"] {
    --m-color: var(--marker-yellow);
    --m-bg: var(--marker-yellow-bg);
    --m-glow: var(--marker-yellow-glow);
  }
  [data-color="green"] {
    --m-color: var(--marker-green);
    --m-bg: var(--marker-green-bg);
    --m-glow: var(--marker-green-glow);
  }
  [data-color="blue"] {
    --m-color: var(--marker-blue);
    --m-bg: var(--marker-blue-bg);
    --m-glow: var(--marker-blue-glow);
  }
  [data-color="purple"] {
    --m-color: var(--marker-purple);
    --m-bg: var(--marker-purple-bg);
    --m-glow: var(--marker-purple-glow);
  }
  .strip {
    width: 30px;
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 10px 4px;
    border-radius: var(--radius);
    border: 1px solid var(--m-color);
    background: linear-gradient(var(--m-bg), var(--m-bg)), var(--bg);
    color: var(--m-color);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.03em;
  }
  .strip .text {
    writing-mode: vertical-rl;
    transform: rotate(180deg);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-height: 100%;
  }
  .strip[data-state="now"] {
    border-width: 2px;
    box-shadow:
      0 0 14px var(--m-glow),
      inset 0 0 8px var(--m-bg);
  }
  .strip[data-state="passed"] {
    opacity: 0.45;
    border-style: dashed;
  }
  .check {
    font-size: 13px;
    line-height: 1;
  }
  .banner {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 12px;
    border-radius: var(--radius);
    border: 2px solid var(--m-color);
    background: linear-gradient(var(--m-bg), var(--m-bg)), var(--bg);
    color: var(--m-color);
    font-size: 13px;
    font-weight: 600;
    box-shadow: 0 0 12px var(--m-glow);
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--m-color);
    flex: none;
  }
</style>
