<script lang="ts">
  import { gridLayout, groupedLayout } from "$lib/logic/grid";
  import { groupByProject } from "$lib/logic/sessions";
  import { hiddenSessions } from "$lib/logic/terminalsTidy";
  import { configStore } from "$lib/stores/config.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import ProjectGroup from "./ProjectGroup.svelte";
  import QuickStart from "./QuickStart.svelte";
  import TerminalCard from "./TerminalCard.svelte";
  import TidyBar from "./TidyBar.svelte";

  let { project }: { project: Project } = $props();

  let width = $state(0);
  let height = $state(0);

  let scoped = $derived(ss.scoped(project.id));
  let hidden = $derived(hiddenSessions(scoped, ss.hidden));
  let shown = $derived(ss.visible(project.id));
  let maximized = $derived(
    shown.some((s) => s.id === ss.maximizedId) ? ss.maximizedId : null,
  );
  const HEADER = 30;
  let groups = $derived(
    ss.scope === "all" && !maximized
      ? groupByProject(shown, configStore.projects)
      : [],
  );
  let grouped = $derived(
    groupedLayout(
      groups.map((g) => g.sessions.length),
      width,
      height,
      HEADER,
    ),
  );
  let grid = $derived(
    maximized
      ? gridLayout(1, width, height)
      : gridLayout(shown.length, width, height),
  );
</script>

<section class="workspace">
  {#if ss.error}
    <p class="error" role="alert">
      {ss.error}
      <button onclick={() => (ss.error = null)}>Dismiss</button>
    </p>
  {/if}
  <TidyBar {project} />
  {#if shown.length === 0 && hidden.length > 0}
    <div class="all-hidden">
      <p>
        All {hidden.length} terminal{hidden.length === 1 ? "" : "s"} are hidden.
      </p>
      <button onclick={() => ss.unhide(hidden.map((s) => s.id))}>
        Show hidden ({hidden.length})
      </button>
    </div>
  {:else if shown.length === 0}
    <QuickStart {project} />
  {:else}
    <!-- Exactly the space for terminals (no padding, no error banner), so cards fit it. -->
    <div class="area" bind:clientWidth={width} bind:clientHeight={height}>
      {#if groups.length > 0}
        <div
          class="groups"
          class:scrolls={grouped.scrolls}
          style="--group-header-height: {HEADER}px"
        >
          {#each groups as g, i (g.project.id)}
            <ProjectGroup
              project={g.project}
              sessions={g.sessions}
              layout={grouped.groups[i]}
              rowHeight={grouped.rowHeight}
            />
          {/each}
        </div>
      {:else}
        <div
          class="grid"
          class:scrolls={grid.scrolls}
          style="grid-template-columns: repeat({grid.cols}, minmax(0, 1fr)); grid-auto-rows: {grid.rowHeight}px"
        >
          {#each shown as s, i (s.id)}
            <TerminalCard
              session={s}
              showProject={ss.scope === "all"}
              span={!maximized && i === shown.length - 1 ? grid.lastSpan : 1}
              hidden={maximized !== null && maximized !== s.id}
            />
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</section>

<style>
  .workspace {
    position: relative;
    flex: 1;
    min-height: 0;
    padding: 8px;
    display: flex;
    flex-direction: column;
  }
  .area {
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }
  .grid {
    height: 100%;
    display: grid;
    gap: 8px;
    overflow: hidden;
  }
  .groups {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: 8px;
    overflow: hidden;
  }
  .groups.scrolls,
  .grid.scrolls {
    overflow-y: auto;
  }
  .error {
    margin: 0 0 8px;
    padding: 8px 12px;
    border-radius: var(--radius);
    background: var(--danger-bg);
    color: var(--danger);
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .all-hidden {
    margin: auto;
    text-align: center;
    color: var(--text-muted);
  }
</style>
