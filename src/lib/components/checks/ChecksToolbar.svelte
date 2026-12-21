<script lang="ts">
  import type { ChecksOrder } from "$lib/logic/checksOrder";
  import { configStore as store } from "$lib/stores/config.svelte";

  let order = $derived<ChecksOrder>(store.config?.ui.checksOrder ?? "newest");
  let openOnly = $derived<boolean>(store.config?.ui.checksOpenOnly ?? false);
  let error = $state<string | null>(null);

  async function saveUi(patch: {
    checksOrder?: ChecksOrder;
    checksOpenOnly?: boolean;
  }) {
    if (!store.config) return;
    error = null;
    try {
      const cfg = $state.snapshot(store.config);
      await store.save({ ...cfg, ui: { ...cfg.ui, ...patch } });
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }

  function setOrder(next: ChecksOrder) {
    if (next !== order) saveUi({ checksOrder: next });
  }

  function setOpenOnly(next: boolean) {
    if (next !== openOnly) saveUi({ checksOpenOnly: next });
  }
</script>

<div class="toolbar">
  <div class="segmented" role="group" aria-label="Checks order">
    <button class:on={order === "newest"} onclick={() => setOrder("newest")}>
      Newest first
    </button>
    <button class:on={order === "oldest"} onclick={() => setOrder("oldest")}>
      Oldest first
    </button>
  </div>

  <div class="segmented" role="group" aria-label="Checks filter">
    <button class:on={openOnly} onclick={() => setOpenOnly(true)}>
      Open only
    </button>
    <button class:on={!openOnly} onclick={() => setOpenOnly(false)}>
      All
    </button>
  </div>

  {#if error}<span class="error">{error}</span>{/if}
</div>

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
</style>
