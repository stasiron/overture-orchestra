<script lang="ts">
  import * as api from "$lib/api/git";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import type { CleanupItem, CleanupResult } from "$lib/types";

  let { onclose }: { onclose: () => void } = $props();

  let items = $state<CleanupItem[] | null>(null);
  let chosen = $state<string[]>([]);
  let results = $state<CleanupResult[] | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);
  const ref = { projectId: gs.projectId ?? "", repo: gs.repo };

  api
    .gitCleanupCandidates(ref)
    .then((list) => ((items = list), (chosen = list.map((i) => i.branch))))
    .catch((e) => (error = String(e)));

  async function run() {
    busy = true;
    try {
      results = await api.gitCleanupRun(
        ref,
        (items ?? []).filter((i) => chosen.includes(i.branch)),
      );
    } catch (e) {
      error = String(e);
    }
    busy = false;
    gs.refresh();
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div
  class="overlay"
  role="presentation"
  onclick={(e) => e.target === e.currentTarget && onclose()}
>
  <div
    class="dialog"
    role="dialog"
    aria-modal="true"
    aria-label="Clean up merged branches"
  >
    <h2>Clean up merged step branches</h2>
    <p>
      For each chosen branch 2O removes its worktree folder (git refuses when it
      has uncommitted or untracked files) and deletes the branch with <code>
        git branch -d
      </code>. Its commits stay in the branch it was merged into. Nothing is
      force-deleted.
    </p>
    {#if error}<p class="error">{error}</p>{/if}
    {#if items === null && !error}<p>Looking for merged branches…</p>{/if}
    {#if items?.length === 0}<p>
        No merged step branches (2o/…) to clean up.
      </p>{/if}
    {#if items?.length && !results}
      <ul>
        {#each items as i (i.branch)}
          <li>
            <label>
              <input type="checkbox" value={i.branch} bind:group={chosen} />
              <code>{i.branch}</code> → merged into <code>{i.base}</code>
              {#if i.worktreePath}<small>worktree {i.worktreePath}</small>{/if}
            </label>
          </li>
        {/each}
      </ul>
    {/if}
    {#if results}
      <ul>
        {#each results as r (r.branch)}
          <li class:fail={!r.ok}>
            <code>{r.branch}</code> — {r.ok ? "" : "kept: "}{r.message}
          </li>
        {/each}
      </ul>
    {/if}
    <footer>
      <button onclick={onclose}>{results ? "Close" : "Cancel"}</button>
      {#if !results}
        <button
          class="primary"
          disabled={busy || chosen.length === 0}
          onclick={run}
        >
          Remove {chosen.length} branch{chosen.length === 1 ? "" : "es"}
        </button>
      {/if}
    </footer>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: start center;
    padding-top: 12vh;
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  .dialog {
    width: min(640px, 92vw);
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
  }
  h2 {
    margin: 0;
    font-size: 18px;
  }
  p,
  small {
    margin: 0;
    color: var(--text-muted);
  }
  ul {
    margin: 0;
    padding-left: 4px;
    list-style: none;
    max-height: 40vh;
    overflow-y: auto;
  }
  li {
    padding: 3px 0;
    overflow-wrap: anywhere;
  }
  .fail,
  .error {
    color: var(--danger);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
