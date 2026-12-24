<script lang="ts">
  import { modelTip, type ModelShare } from "$lib/logic/tokens";

  let { models }: { models: ModelShare[] } = $props();
</script>

<div class="bar" role="img" aria-label="Tokens by model">
  {#each models as m (m.model)}
    <div
      class="seg"
      style:flex={m.total}
      style:background={m.color}
      title={modelTip(m)}
    ></div>
  {/each}
</div>

<style>
  .bar {
    display: flex;
    gap: 1px;
    height: 10px;
    border-radius: 5px;
    overflow: hidden;
    background: var(--meter-track);
  }
  .seg {
    min-width: 3px;
  }
</style>
