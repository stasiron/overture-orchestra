<script lang="ts">
  import { onMount } from "svelte";
  import { METRICS } from "$lib/logic/monitor";
  import { monitorStore } from "$lib/stores/monitor.svelte";
  import UsageChart from "./UsageChart.svelte";

  onMount(() => monitorStore.start());
</script>

<section aria-label="Live usage">
  <h2>Live usage</h2>
  <div class="grid">
    {#each METRICS as m (m.label)}
      <UsageChart metric={m} samples={monitorStore.samples} />
    {/each}
  </div>
</section>

<style>
  h2 {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
    gap: 10px;
  }
</style>
