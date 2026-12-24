<script lang="ts">
  import { BUILD_MAP_NOTE, MAP_PROMPT } from "$lib/logic/codemap";
  import { configStore } from "$lib/stores/config.svelte";
  import { launcherStore } from "$lib/stores/launcher.svelte";
  import { plansStore } from "$lib/stores/plans.svelte";
  import type { Project } from "$lib/types";

  let { project }: { project: Project } = $props();

  function buildMap() {
    launcherStore.open({
      projectId: project.id,
      allowAgents: true,
      agentsOnly: true,
      prompt: MAP_PROMPT,
      note: BUILD_MAP_NOTE,
      onStarted: (external) => {
        if (!external) plansStore.view = "terminals";
      },
    });
  }
</script>

<div class="empty">
  <div class="card">
    <h2>Code map</h2>
    <p class="desc">
      Explore this project's files, symbols and dependencies as an interactive
      Understand-Anything graph. An agent builds it with <code>
        /understand
      </code>; 2O only shows the result.
    </p>
    <div class="actions">
      <button class="primary" onclick={buildMap}>Build map</button>
      <button onclick={() => configStore.openSkills()}>Install plugin</button>
    </div>
  </div>
</div>

<style>
  .empty {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
    padding: 24px;
  }
  .card {
    max-width: 480px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 20px 22px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
  }
  h2 {
    margin: 0;
    font-size: 16px;
  }
  .desc {
    margin: 0;
    color: var(--text-muted);
    font-size: 13px;
  }
  code {
    color: var(--text);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
  }
</style>
