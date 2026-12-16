<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { appQuit, onConfirmQuit } from "$lib/api/app";
  import { confirmWarning } from "$lib/api/dialog";
  import AppShell from "$lib/components/layout/AppShell.svelte";
  import LimitRings from "$lib/components/layout/LimitRings.svelte";
  import Notices from "$lib/components/layout/Notices.svelte";
  import ProjectList from "$lib/components/projects/ProjectList.svelte";
  import WelcomePanel from "$lib/components/projects/WelcomePanel.svelte";
  import SettingsView from "$lib/components/settings/SettingsView.svelte";
  import BoardView from "$lib/components/board/BoardView.svelte";
  import OrchestratorDialog from "$lib/components/board/OrchestratorDialog.svelte";
  import Launcher from "$lib/components/workspace/Launcher.svelte";
  import ProjectBar from "$lib/components/workspace/ProjectBar.svelte";
  import TerminalWorkspace from "$lib/components/workspace/TerminalWorkspace.svelte";
  import { mainScreen } from "$lib/logic/projects";
  import { configStore as store } from "$lib/stores/config.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { usageStore } from "$lib/stores/usage.svelte";

  let screen = $derived(
    mainScreen(store.view, store.projects.length, store.selected !== null),
  );

  $effect(() => {
    const id = store.selected?.id;
    if (id) plansStore.load(id);
  });

  onMount(() => {
    store.load();
    sessionsStore.init();
    plansStore.init();
    usageStore.start();
    const off = onConfirmQuit(async (running) => {
      const ok = await confirmWarning(
        `${running} terminal session(s) are still running. Quit 2O and stop them?`,
        "Quit 2O",
      );
      if (ok) await appQuit(true);
    });
    return () => {
      off.then((f) => f());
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
    <LimitRings />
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
      <ProjectBar project={store.selected} />
      <!-- Both stay mounted so terminals keep their state while the board is shown. -->
      <div class="pane" class:hidden={plansStore.view !== "board"}>
        <BoardView />
      </div>
      <div class="pane" class:hidden={plansStore.view !== "terminals"}>
        <TerminalWorkspace project={store.selected} />
      </div>
    {:else}
      <WelcomePanel firstRun={screen === "welcome"} />
    {/if}
  {/snippet}
</AppShell>
<Launcher />
<OrchestratorDialog />

<style>
  .pane {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .pane.hidden {
    display: none;
  }
  .brand {
    font-weight: 700;
    font-size: 18px;
    padding: 14px 16px 0;
  }
  .settings-link {
    margin: 0 8px 8px;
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
</style>
