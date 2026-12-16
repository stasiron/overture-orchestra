<script lang="ts">
  import { gridLayout } from "$lib/logic/grid";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import QuickStart from "./QuickStart.svelte";
  import TerminalCard from "./TerminalCard.svelte";

  let { project }: { project: Project } = $props();

  let width = $state(0);
  let height = $state(0);

  let shown = $derived(ss.visible(project.id));
  let maximized = $derived(
    shown.some((s) => s.id === ss.maximizedId) ? ss.maximizedId : null,
  );
  let grid = $derived(
    maximized
      ? gridLayout(1, width, height)
      : gridLayout(shown.length, width, height),
  );
</script>

<section class="workspace" bind:clientWidth={width} bind:clientHeight={height}>
  {#if ss.error}
    <p class="error" role="alert">
      {ss.error}
      <button onclick={() => (ss.error = null)}>Dismiss</button>
    </p>
  {/if}
  {#if shown.length === 0}
    <QuickStart {project} />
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
  .grid {
    flex: 1;
    min-height: 0;
    display: grid;
    gap: 8px;
    overflow: hidden;
  }
  .grid.scrolls {
    overflow-y: auto;
    padding-right: 4px;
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
</style>
