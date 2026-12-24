<script lang="ts">
  import type { TaskState } from "$lib/logic/board";
  import {
    activeMarkers,
    markerState,
    markersAfterWave,
  } from "$lib/logic/markers";
  import type { WaveStatus } from "$lib/logic/waves";
  import type { PlanMarker } from "$lib/types";
  import WaveMarker from "./WaveMarker.svelte";

  let {
    markers,
    waves,
    states,
    wave = 0,
    layout = "vertical",
  }: {
    markers: PlanMarker[];
    waves: WaveStatus[];
    states: Record<number, TaskState>;
    /** 1-based wave number for vertical slots; unused for banner layout. */
    wave?: number;
    layout?: "vertical" | "banner";
  } = $props();

  let items = $derived(
    layout === "banner"
      ? activeMarkers(markers, waves, states)
      : markersAfterWave(markers, wave),
  );
</script>

{#if layout === "banner"}
  {#each items as m, idx (`${m.afterWave}-${idx}-${m.text}`)}
    <WaveMarker marker={m} state="now" layout="banner" />
  {/each}
{:else if items.length > 0}
  <div class="marker-slot">
    {#each items as m, idx (`${m.afterWave}-${idx}-${m.text}`)}
      <WaveMarker marker={m} state={markerState(m, waves, states)} />
    {/each}
  </div>
{/if}

<style>
  .marker-slot {
    position: relative;
    flex: none;
    display: flex;
    gap: 6px;
    margin: 0 -16px;
  }
  .marker-slot:last-child {
    margin-right: 0;
  }
</style>
