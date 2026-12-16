<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import type { GroupLayout } from "$lib/logic/grid";
  import { launcherStore } from "$lib/stores/launcher.svelte";
  import type { Project, SessionInfo } from "$lib/types";
  import TerminalCard from "./TerminalCard.svelte";

  let {
    project,
    sessions,
    layout,
    rowHeight,
  }: {
    project: Project;
    sessions: SessionInfo[];
    layout: GroupLayout;
    rowHeight: number;
  } = $props();
</script>

<section class="group" style="--group-color: {project.color}">
  <header>
    <span class="dot"></span>
    <strong>{project.name}</strong>
    <span class="count">{sessions.length}</span>
    <button
      class="add"
      title="New terminal in {project.name}"
      onclick={() => launcherStore.open({ projectId: project.id })}
    >
      <Icon name="plus" size={14} />
    </button>
  </header>
  <div
    class="grid"
    style="grid-template-columns: repeat({layout.cols}, minmax(0, 1fr)); grid-auto-rows: {rowHeight}px"
  >
    {#each sessions as s, i (s.id)}
      <TerminalCard
        session={s}
        showProject={false}
        span={i === sessions.length - 1 ? layout.lastSpan : 1}
      />
    {/each}
  </div>
</section>

<style>
  header {
    height: var(--group-header-height);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 4px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--group-color);
  }
  .count {
    color: var(--text-muted);
    font-size: 12px;
  }
  .add {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-muted);
  }
  .add:hover {
    background: var(--bg-hover);
    color: var(--text);
  }
  .grid {
    display: grid;
    gap: 8px;
  }
</style>
