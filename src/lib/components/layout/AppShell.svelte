<script lang="ts">
  import type { Snippet } from "svelte";
  import TrustAgyDialog from "$lib/components/board/TrustAgyDialog.svelte";
  import BuddyLayer from "$lib/components/buddy/BuddyLayer.svelte";
  import PromptWizard from "$lib/components/buddy/PromptWizard.svelte";
  import ChatPanel from "$lib/components/chat/ChatPanel.svelte";
  import { readableTextColor } from "$lib/logic/color";
  import { learningStore } from "$lib/stores/learning.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import GlossaryDialog from "./GlossaryDialog.svelte";
  import RestoreBanner from "./RestoreBanner.svelte";

  let {
    projectColor,
    sidebar,
    main,
  }: {
    projectColor: string | null;
    sidebar: Snippet;
    main: Snippet;
  } = $props();

  let style = $derived(
    projectColor
      ? `--project-color: ${projectColor}; --project-text: ${readableTextColor(projectColor)}`
      : "",
  );
</script>

<div class="shell" {style}>
  <aside class="sidebar">{@render sidebar()}</aside>
  <main class="main">
    <RestoreBanner />
    {@render main()}
  </main>
  <ChatPanel />
  <GlossaryDialog />
  <TrustAgyDialog />
  <ConfirmDialog />
  {#if learningStore.active(null)}<BuddyLayer />{/if}
  <PromptWizard />
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: var(--sidebar-width) 1fr;
    grid-template-rows: minmax(0, 1fr);
    height: 100vh;
  }
  .sidebar {
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border);
    overflow-y: auto;
    display: flex;
    flex-direction: column;
  }
  .main {
    overflow: hidden;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }
</style>
