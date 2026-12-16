<script lang="ts">
  import type { Snippet } from "svelte";
  import { readableTextColor } from "$lib/logic/color";

  let {
    projectColor,
    sidebar,
    main,
    dock,
  }: {
    projectColor: string | null;
    sidebar: Snippet;
    main: Snippet;
    dock?: Snippet;
  } = $props();

  let style = $derived(
    projectColor
      ? `--project-color: ${projectColor}; --project-text: ${readableTextColor(projectColor)}`
      : "",
  );
</script>

<div class="shell" {style}>
  <aside class="sidebar">{@render sidebar()}</aside>
  <main class="main">{@render main()}</main>
  <section class="dock" aria-label="Terminals">{@render dock?.()}</section>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: var(--sidebar-width) 1fr;
    grid-template-rows: minmax(0, 1fr) auto;
    height: 100vh;
  }
  .sidebar {
    grid-row: 1 / span 2;
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
  }
  .main {
    overflow: auto;
    min-width: 0;
  }
  .dock {
    min-height: var(--dock-height);
    border-top: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
</style>
