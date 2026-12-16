<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { appQuit, onConfirmQuit } from "$lib/api/app";
  import { confirmWarning } from "$lib/api/dialog";
  import { onTerminalsDetached, terminalsWindowSet } from "$lib/api/windows";
  import AppShell from "$lib/components/layout/AppShell.svelte";
  import Notices from "$lib/components/layout/Notices.svelte";
  import ProjectList from "$lib/components/projects/ProjectList.svelte";
  import WelcomePanel from "$lib/components/projects/WelcomePanel.svelte";
  import SettingsView from "$lib/components/settings/SettingsView.svelte";
  import TerminalDock from "$lib/components/terminal/TerminalDock.svelte";
  import { mainScreen } from "$lib/logic/projects";
  import { configStore as store } from "$lib/stores/config.svelte";

  let screen = $derived(
    mainScreen(store.view, store.projects.length, store.selected !== null),
  );

  let detached = $state(false);

  onMount(() => {
    store.load().then(() => {
      detached = store.config?.ui.terminalsDetached ?? false;
    });
    const offDetached = onTerminalsDetached((d) => (detached = d));
    const off = onConfirmQuit(async (running) => {
      const ok = await confirmWarning(
        `${running} terminal session(s) are still running. Quit 2O and stop them?`,
        "Quit 2O",
      );
      if (ok) await appQuit(true);
    });
    return () => {
      off.then((f) => f());
      offDetached.then((f) => f());
    };
  });
</script>

<AppShell projectColor={store.selected?.color ?? null}>
  {#snippet sidebar()}
    <div class="brand">2O</div>
    <ProjectList
      projects={store.projects}
      selectedId={store.view === "project" ? store.selectedId : null}
      onselect={(id) => store.select(id)}
      onadd={() => store.pickAndAddProject()}
    />
    <button
      class="settings-link"
      class:active={store.view === "settings"}
      onclick={() => store.openSettings()}
    >
      <span aria-hidden="true">⚙</span> Settings
    </button>
  {/snippet}
  {#snippet main()}
    <Notices />
    {#if screen === "settings"}
      <SettingsView />
    {:else if screen === "project" && store.selected}
      <header class="project-header">
        <h1>{store.selected.name}</h1>
        <span class="path">{store.selected.path}</span>
      </header>
    {:else}
      <WelcomePanel firstRun={screen === "welcome"} />
    {/if}
  {/snippet}
  {#snippet dock()}
    {#if detached}
      <div class="detached">
        Terminals are open in their own window.
        <button onclick={() => terminalsWindowSet(false)}>Attach here</button>
      </div>
    {:else}
      <TerminalDock />
    {/if}
  {/snippet}
</AppShell>

<style>
  .brand {
    font-weight: 700;
    font-size: 18px;
    padding: 14px 16px 0;
  }
  .settings-link {
    margin: auto 8px 8px;
    padding: 8px 12px;
    text-align: left;
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .settings-link.active {
    background: var(--bg-selected);
    border-color: var(--accent);
  }
  .detached {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 6px 12px;
    color: var(--text-muted);
  }
  .project-header {
    background: var(--project-color);
    color: var(--project-text);
    padding: 14px 20px;
    display: flex;
    align-items: baseline;
    gap: 16px;
  }
  .project-header h1 {
    margin: 0;
    font-size: 20px;
  }
  .path {
    opacity: 0.8;
    font-size: 12px;
  }
</style>
