<script lang="ts">
  import { configStore } from "$lib/stores/config.svelte";

  let { id }: { id: string | null } = $props();

  let agent = $derived(configStore.config?.agents.find((a) => a.id === id));
</script>

<span class="agent">
  <span class="dot" style:background={agent?.color ?? "var(--text-muted)"}
  ></span>
  {agent?.label ?? id ?? "Shell"}
</span>

<style>
  .agent {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    white-space: nowrap;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex: none;
  }
</style>
