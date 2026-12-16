<script lang="ts">
  import { onMount } from "svelte";
  import { confirmWarning } from "$lib/api/dialog";
  import { terminalsWindowSet } from "$lib/api/windows";
  import { configStore } from "$lib/stores/config.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import NewSessionMenu from "./NewSessionMenu.svelte";
  import SessionTab from "./SessionTab.svelte";
  import TerminalPanels from "./TerminalPanels.svelte";

  /** `fill`: the dock is the whole window (detached terminals). */
  let { fill = false }: { fill?: boolean } = $props();

  onMount(() => {
    ss.init().catch((e) => (ss.error = String(e)));
  });

  const projectOf = (id: string) =>
    configStore.config?.projects.find((p) => p.id === id);
  const colorOf = (id: string) => projectOf(id)?.color ?? "var(--accent)";

  const panels = $derived(ss.split ? [ss.activeId, ss.splitId] : [ss.activeId]);
  const showBody = $derived(fill || (!ss.collapsed && ss.list.length > 0));

  async function closeTab(id: string) {
    const s = ss.byId(id);
    if (!s) return;
    if (s.status !== "exited") {
      const ok = await confirmWarning(
        `Stop "${s.title}"? The program in this terminal will be closed.`,
        "Close terminal",
      );
      if (!ok) return;
    }
    await ss.close(id);
  }
</script>

<div class="dock" class:fill>
  <div class="bar">
    <div class="tabs" role="tablist">
      {#each ss.list as s (s.id)}
        <SessionTab
          session={s}
          color={colorOf(s.projectId)}
          project={projectOf(s.projectId)?.name ?? ""}
          active={panels.includes(s.id)}
          onselect={() => ss.show(s.id)}
          onclose={() => closeTab(s.id)}
        />
      {:else}
        <span class="hint">Terminals</span>
      {/each}
    </div>
    <NewSessionMenu />
    <button
      class:on={ss.split}
      title={ss.split ? "Show one panel" : "Show two panels side by side"}
      onclick={() => ss.toggleSplit()}
    >
      {ss.split ? "1 panel" : "2 panels"}
    </button>
    <button
      title={fill
        ? "Move terminals back into the main window"
        : "Open terminals in their own window (e.g. on a second monitor)"}
      onclick={() =>
        terminalsWindowSet(!fill).catch((e) => (ss.error = String(e)))}
    >
      {fill ? "Attach" : "Detach"}
    </button>
    {#if !fill && ss.list.length > 0}
      <button
        title={ss.collapsed ? "Show terminals" : "Hide terminals"}
        onclick={() => (ss.collapsed = !ss.collapsed)}
      >
        {ss.collapsed ? "▴" : "▾"}
      </button>
    {/if}
  </div>
  {#if ss.error}
    <p class="error">{ss.error}</p>
  {/if}
  {#if showBody}
    <TerminalPanels {panels} {fill} {colorOf} />
  {/if}
</div>

<style>
  .dock {
    display: flex;
    flex-direction: column;
  }
  .dock.fill {
    height: 100vh;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 8px;
    min-height: var(--dock-height);
  }
  .tabs {
    flex: 1;
    display: flex;
    gap: 6px;
    overflow-x: auto;
    min-width: 0;
  }
  .hint {
    color: var(--text-muted);
  }
  button.on {
    border-color: var(--accent);
  }
  .error {
    margin: 0 8px 6px;
  }
</style>
