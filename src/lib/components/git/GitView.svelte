<script lang="ts">
  import { untrack } from "svelte";
  import { repoLabel } from "$lib/logic/repos";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import BranchDetail from "./BranchDetail.svelte";
  import BranchTree from "./BranchTree.svelte";
  import CleanupDialog from "./CleanupDialog.svelte";
  import MergeQueue from "./MergeQueue.svelte";

  let { project }: { project: Project } = $props();

  const REFRESH_MS = 30_000;
  let cleaning = $state(false);
  const refresh = () => gs.refresh(true, project.githubEnabled);
  let selected = $derived(
    gs.snapshot?.branches.find((b) => b.name === gs.selected),
  );
  // A task that ends usually leaves new commits: refresh when one exits.
  let exitedTasks = $derived(
    ss.list.filter(
      (s) =>
        s.projectId === project.id &&
        s.kind === "task" &&
        s.status === "exited",
    ).length,
  );

  // `untrack`: the stores read their own state; the effects only follow the project and exits.
  $effect(() => {
    const id = project.id;
    untrack(() => {
      gs.open(id).then(() => gs.loadPrs(project.githubEnabled));
      ps.load(id);
    });
    const timer = setInterval(() => untrack(refresh), REFRESH_MS);
    return () => clearInterval(timer);
  });
  let seenExits = -1;
  $effect(() => {
    const n = exitedTasks;
    untrack(() => {
      if (seenExits >= 0 && n > seenExits) refresh();
      seenExits = n;
    });
  });
</script>

<div class="git">
  <div class="toolbar">
    {#if gs.repos.length > 1}
      <div class="segmented" role="group" aria-label="Repository">
        {#each gs.repos as r (r)}
          <button class:on={gs.repo === r} onclick={() => gs.chooseRepo(r)}>
            {repoLabel(r)}
          </button>
        {/each}
      </div>
    {/if}
    <button onclick={refresh} disabled={gs.loading}>
      {gs.loading ? "Refreshing…" : "Refresh"}
    </button>
    <span class="spacer"></span>
    <button
      title="Remove merged 2o/… branches and their worktrees"
      onclick={() => (cleaning = true)}
    >
      Clean up…
    </button>
  </div>

  {#if gs.error}<p class="note error">{gs.error}</p>{/if}
  {#if gs.snapshot?.dirty}
    <p class="note">
      {repoLabel(gs.repo)} has uncommitted changes in its own folder.
    </p>
  {/if}
  {#each gs.snapshot?.warnings ?? [] as w (w)}<p class="note">{w}</p>{/each}
  {#if gs.prWarning}<p class="note">{gs.prWarning}</p>{/if}

  {#if gs.snapshot}<MergeQueue branches={gs.snapshot.branches} />{/if}
  {#if cleaning}<CleanupDialog onclose={() => (cleaning = false)} />{/if}

  <div class="main">
    <div class="list">
      {#if gs.snapshot}
        <BranchTree snapshot={gs.snapshot} />
      {:else if !gs.error}
        <p class="empty">Reading branches…</p>
      {/if}
    </div>
    {#if selected}<BranchDetail branch={selected} />{/if}
  </div>
</div>

<style>
  .git {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 12px 16px 0;
  }
  .toolbar {
    display: flex;
    gap: 8px;
    align-items: center;
  }
  .spacer {
    flex: 1;
  }
  .note {
    margin: 0;
    padding: 6px 10px;
    border-radius: var(--radius);
    font-size: 12px;
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .note.error {
    background: var(--danger-bg);
    color: var(--danger);
  }
  .main {
    flex: 1;
    min-height: 0;
    display: flex;
    margin: 0 -16px;
    border-top: 1px solid var(--border);
  }
  .list {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 8px;
  }
  .empty {
    color: var(--text-muted);
    padding: 8px;
  }
</style>
