<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { glossaryDialog } from "$lib/components/layout/glossary-dialog.svelte";
  import { orchestratorDialog } from "$lib/components/board/orchestrator-dialog.svelte";
  import { canAsk } from "$lib/logic/chat";
  import { chatStore } from "$lib/stores/chat.svelte";
  import { launcherStore } from "$lib/stores/launcher.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import type { Project } from "$lib/types";
  import ProjectTabs from "./ProjectTabs.svelte";

  let { project }: { project: Project } = $props();
</script>

<header class="bar">
  <div class="row">
    <span class="dot" aria-hidden="true"></span>
    <div class="name" title={`${project.name}\n${project.path}`}>
      <h1>{project.name}</h1>
      <span class="path">{project.path}</span>
    </div>
    <ProjectTabs {project} />
    <button
      class="action"
      title="Glossary: what the words in 2O mean (F1)"
      aria-label="Glossary"
      onclick={() => glossaryDialog.toggle()}
    >
      <Icon name="book" /> <span class="text">Glossary</span>
    </button>
    {#if canAsk(summariesStore.enabled, project.hideAi)}
      <button
        class="action"
        title="Ask the local model about this project"
        onclick={() => chatStore.openProject(project.id)}
      >
        Ask
      </button>
    {/if}
    {#if !project.hideAi}
      <button
        class="action"
        title="Start the orchestrator agent for this project"
        data-learn="orchestrator"
        onclick={() => orchestratorDialog.open()}
      >
        Orchestrator
      </button>
    {/if}
    <button
      class="action primary"
      title="New terminal (Ctrl+Shift+T)"
      aria-label="New terminal"
      data-learn="new-terminal"
      onclick={() => launcherStore.open({ projectId: project.id })}
    >
      <Icon name="plus" /> <span class="text">New terminal</span>
      <kbd>Ctrl+Shift+T</kbd>
    </button>
  </div>
</header>

<style>
  /* The bar is measured, not the window: the sidebar takes a fixed part of it. */
  .bar {
    container-type: inline-size;
    height: var(--bar-height);
    flex: none;
    border-bottom: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  .row {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 14px;
  }
  .dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--project-color);
    flex: none;
  }
  .name {
    display: flex;
    align-items: baseline;
    gap: 10px;
    min-width: 60px;
    flex: 1;
  }
  h1,
  .path {
    margin: 0;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  h1 {
    font-size: 16px;
  }
  .path {
    /* Gives way before the project name does. */
    flex-shrink: 1000;
    color: var(--text-muted);
    font-size: 12px;
  }
  .action {
    flex: none;
    white-space: nowrap;
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }
  @container (max-width: 1300px) {
    .path,
    kbd {
      display: none;
    }
    .row {
      gap: 10px;
    }
  }
  @container (max-width: 980px) {
    .action .text {
      display: none;
    }
  }
</style>
