<script lang="ts">
  import { onMount } from "svelte";
  import Term from "$lib/components/ui/Term.svelte";
  import { METRICS, barShares, reading } from "$lib/logic/monitor";
  import { monitorStore } from "$lib/stores/monitor.svelte";

  let last = $derived(monitorStore.samples.at(-1));
  onMount(() => monitorStore.start());
</script>

<section class="usage-mini" aria-label="Live usage">
  <header>
    <span class="title">Live usage</span>
    <Term term="Live usage" />
  </header>
  {#each METRICS as m (m.label)}
    {@const r = reading(m, last)}
    {@const share = barShares(m, last)}
    <div class="row" title={r.tip}>
      <span class="name">{m.label}</span>
      <span class="bar" role="img" aria-label={r.tip}>
        <span class="own" style="width: {share.own}%"></span>
        <span class="rest" style="width: {share.rest}%"></span>
      </span>
      <span class="value">{r.total} <small>2O {r.own}</small></span>
    </div>
  {/each}
</section>

<style>
  .usage-mini {
    margin: 0 8px 8px;
    padding: 8px 10px 6px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
  }
  header {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .title {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .row {
    display: grid;
    grid-template-columns: 36px 1fr 112px;
    align-items: center;
    gap: 6px;
    font-size: 11px;
  }
  .bar {
    display: flex;
    height: 6px;
    border-radius: 999px;
    overflow: hidden;
    background: var(--meter-track);
  }
  .own {
    background: var(--usage-own);
  }
  .rest {
    background: var(--usage-rest);
  }
  .value {
    text-align: right;
    white-space: nowrap;
  }
  small {
    color: var(--text-muted);
  }
</style>
