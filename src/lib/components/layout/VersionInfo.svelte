<script lang="ts">
  import { onMount } from "svelte";
  import { appInfo, type AppInfo } from "$lib/api/app";
  import { formatDateTime } from "$lib/logic/deploy";

  let info = $state<AppInfo | null>(null);

  onMount(async () => {
    info = await appInfo().catch(() => null);
  });
</script>

<div class="brand">
  2O
  {#if info}
    <span class="version">v{info.version}</span>
    {#if info.updatedMs !== null}
      <span class="updated">Updated {formatDateTime(info.updatedMs)}</span>
    {/if}
  {/if}
</div>

<style>
  .brand {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    column-gap: 8px;
    font-weight: 700;
    font-size: 18px;
    padding: 14px 16px 0;
  }
  .version,
  .updated {
    font-weight: 400;
    font-size: 12px;
    color: var(--text-muted);
  }
  .updated {
    flex-basis: 100%;
  }
</style>
