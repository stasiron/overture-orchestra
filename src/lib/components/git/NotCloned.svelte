<script lang="ts">
  import { untrack } from "svelte";
  import { cloneDialog } from "$lib/components/projects/clone-dialog.svelte";
  import type { Project } from "$lib/types";

  let { project, running }: { project: Project; running: boolean } = $props();
  let url = $state("");
  let error = $state<string | null>(null);
  let busy = $state(false);

  $effect(() => {
    const saved = cloneDialog.urlOf(project.id);
    untrack(() => {
      url = saved;
      error = null;
    });
  });

  async function retry(e: SubmitEvent) {
    e.preventDefault();
    if (busy || running) return;
    busy = true;
    error = null;
    try {
      error = await cloneDialog.retry(project, url);
    } finally {
      busy = false;
    }
  }
</script>

<div class="not-cloned">
  <h3>Not a git repository yet</h3>
  <p class="hint">
    {#if running}
      Cloning in the Git terminal below…
    {:else}
      This folder has no git repository yet. Check the address and retry
      cloning, or finish it in the Git terminal.
    {/if}
  </p>
  <form class="row" onsubmit={retry}>
    <input
      type="text"
      placeholder="https://github.com/user/repo.git or git@host:user/repo.git"
      bind:value={url}
      disabled={running || busy}
    />
    <button
      class="primary"
      type="submit"
      disabled={running || busy || !url.trim()}
    >
      Retry clone
    </button>
  </form>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
</div>

<style>
  .not-cloned {
    max-width: 540px;
    margin: 24px auto;
    padding: 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg-elevated);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  h3,
  .hint,
  .error {
    margin: 0;
  }
  .hint {
    color: var(--text-muted);
    font-size: 13px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .row input {
    flex: 1;
    min-width: 0;
  }
  .error {
    font-size: 12px;
  }
</style>
