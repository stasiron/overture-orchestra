<script lang="ts">
  import "../app.css";
  import { onMount, untrack } from "svelte";
  import { appQuit, onConfirmQuit } from "$lib/api/app";
  import { confirmWarning } from "$lib/api/dialog";
  import AppShell from "$lib/components/layout/AppShell.svelte";
  import Notices from "$lib/components/layout/Notices.svelte";
  import Sidebar from "$lib/components/layout/Sidebar.svelte";
  import NowView from "$lib/components/overview/NowView.svelte";
  import WelcomePanel from "$lib/components/projects/WelcomePanel.svelte";
  import SettingsView from "$lib/components/settings/SettingsView.svelte";
  import SkillsView from "$lib/components/skills/SkillsView.svelte";
  import LearnView from "$lib/components/learn/LearnView.svelte";
  import BoardView from "$lib/components/board/BoardView.svelte";
  import ChecksView from "$lib/components/checks/ChecksView.svelte";
  import DeploymentsView from "$lib/components/deploy/DeploymentsView.svelte";
  import HistoryView from "$lib/components/history/HistoryView.svelte";
  import GitView from "$lib/components/git/GitView.svelte";
  import MapView from "$lib/components/map/MapView.svelte";
  import OrchestratorDialog from "$lib/components/board/OrchestratorDialog.svelte";
  import Launcher from "$lib/components/workspace/Launcher.svelte";
  import ProjectBar from "$lib/components/workspace/ProjectBar.svelte";
  import TerminalWorkspace from "$lib/components/workspace/TerminalWorkspace.svelte";
  import { mainScreen } from "$lib/logic/projects";
  import { visibleView } from "$lib/logic/projectAi";
  import { autoFetchStore } from "$lib/stores/autoFetch.svelte";
  import { checksStore } from "$lib/stores/checks.svelte";
  import { configStore as store } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import { localAnswersStore } from "$lib/stores/localAnswers.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import { programsStore } from "$lib/stores/programs.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import { usageStore } from "$lib/stores/usage.svelte";

  let screen = $derived(
    mainScreen(store.view, store.projects.length, store.selected !== null),
  );

  $effect(() => {
    const id = store.selected?.id;
    if (id) plansStore.load(id);
  });

  $effect(() => {
    const p = store.selected;
    if (!p) return;
    const next = visibleView(plansStore.view, p.hideAi);
    if (next !== plansStore.view) plansStore.view = next;
  });

  $effect(() => {
    const p = screen === "project" ? store.selected : null;
    void p?.autoFetch;
    untrack(() => autoFetchStore.setProject(p));
  });

  // A closed terminal takes its summary with it.
  $effect(() => {
    const ids = sessionsStore.list.map((s) => s.id);
    untrack(() => localAnswersStore.prune(ids));
  });

  onMount(() => {
    const sessions = sessionsStore.init();
    store.load().then(async () => {
      usageStore.refreshAgy();
      await sessions;
      await programsStore.autoUpdate();
    });
    checksStore.load();
    plansStore.init();
    summariesStore.init();
    localAnswersStore.init();
    learningStore.init();
    usageStore.start();
    const stopFetch = autoFetchStore.start();
    const off = onConfirmQuit(async (running) => {
      const ok = await confirmWarning(
        `${running} terminal session(s) are still running. Quit 2O and stop them?`,
        "Quit 2O",
      );
      if (ok) await appQuit(true);
    });
    return () => {
      stopFetch();
      off.then((f) => f());
    };
  });
</script>

<AppShell projectColor={store.selected?.color ?? null}>
  {#snippet sidebar()}
    <Sidebar />
  {/snippet}
  {#snippet main()}
    <Notices />
    {#if screen === "settings"}
      <SettingsView />
    {:else if screen === "now"}
      <NowView />
    {:else if screen === "skills"}
      <SkillsView />
    {:else if screen === "learn"}
      <LearnView />
    {:else if screen === "project" && store.selected}
      <ProjectBar project={store.selected} />
      <!-- Stay mounted so terminals, board and an open code map keep their state. -->
      <div class="pane" class:hidden={plansStore.view !== "board"}>
        <BoardView />
      </div>
      <div class="pane" class:hidden={plansStore.view !== "terminals"}>
        <TerminalWorkspace project={store.selected} />
      </div>
      <div class="pane" class:hidden={plansStore.view !== "map"}>
        <MapView project={store.selected} active={plansStore.view === "map"} />
      </div>
      {#if plansStore.view === "git"}<GitView project={store.selected} />{/if}
      {#if plansStore.view === "checks"}<ChecksView />{/if}
      {#if plansStore.view === "deploy"}<DeploymentsView
          project={store.selected}
        />{/if}
      {#if plansStore.view === "history"}<HistoryView
          project={store.selected}
        />{/if}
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
</style>
