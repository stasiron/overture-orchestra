<script lang="ts">
  import { cloneDialog } from "$lib/components/projects/clone-dialog.svelte";
  import { configStore as store } from "$lib/stores/config.svelte";

  let { firstRun }: { firstRun: boolean } = $props();
</script>

<div class="welcome">
  {#if firstRun}
    <h1>Welcome to 2O</h1>
    <p>
      Add a project to get started: pick the folder of a git repository you want
      agents to work on.
    </p>
    <div class="actions">
      <button class="primary" onclick={() => store.pickAndAddProject()}>
        Add folder…
      </button>
      <button onclick={() => cloneDialog.show()}>Clone from address…</button>
      <button onclick={() => store.openSettings()}>Open settings</button>
    </div>
  {:else}
    <h1>Choose a project</h1>
    <p>Select a project in the sidebar, or add another one.</p>
    <div class="actions">
      <button onclick={() => store.pickAndAddProject()}>Add folder…</button>
      <button onclick={() => cloneDialog.show()}>Clone from address…</button>
    </div>
  {/if}
</div>

<style>
  .welcome {
    max-width: 480px;
    margin: 12vh auto 0;
    padding: 28px;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    text-align: center;
  }
  h1 {
    margin: 0 0 8px;
    font-size: 22px;
  }
  p {
    color: var(--text-muted);
    margin: 0 0 20px;
  }
  .actions {
    display: flex;
    gap: 10px;
    justify-content: center;
  }
  .actions button {
    padding: 8px 16px;
  }
</style>
