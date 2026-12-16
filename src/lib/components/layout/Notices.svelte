<script lang="ts">
  import { configStore as store } from "$lib/stores/config.svelte";
</script>

{#if store.loadError}
  <p class="error">Could not load configuration: {store.loadError}</p>
{/if}
{#if store.warnings.length > 0}
  <div class="banner warning" role="alert">
    <ul>
      {#each store.warnings as w}<li>{w}</li>{/each}
    </ul>
    <button onclick={() => store.dismissWarnings()}>Dismiss</button>
  </div>
{/if}
{#if store.notice}
  <div
    class="banner"
    class:warning={store.notice.kind === "info"}
    class:error={store.notice.kind === "error"}
    role="status"
  >
    <span>{store.notice.text}</span>
    <button onclick={() => (store.notice = null)}>Dismiss</button>
  </div>
{/if}

<style>
  .banner {
    display: flex;
    gap: 12px;
    align-items: flex-start;
    justify-content: space-between;
    padding: 8px 16px;
    margin: 0;
    border-radius: 0;
  }
  .warning {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .banner ul {
    margin: 0;
    padding-left: 18px;
  }
</style>
