<script lang="ts">
  import { untrack } from "svelte";
  import { repoLabel } from "$lib/logic/repos";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitTerminalStore as gt } from "$lib/stores/gitTerminal.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import BranchDetail from "./BranchDetail.svelte";
  import BranchTree from "./BranchTree.svelte";
  import CleanupDialog from "./CleanupDialog.svelte";
  import GitActions from "./GitActions.svelte";
  import GitCommandDialog from "./GitCommandDialog.svelte";
  import GitGraph from "./GitGraph.svelte";
  import GitTerminal from "./GitTerminal.svelte";
  import GitToolbar from "./GitToolbar.svelte";
  import MergeQueue from "./MergeQueue.svelte";
  import { gitCommandUi } from "./git-command.svelte";

  let { project }: { project: Project } = $props();
  const REFRESH_MS = 30_000;
  let cleaning = $state(false);
  const refresh = () => gs.refresh(true, project.githubEnabled);
  let selected = $derived(
    gs.snapshot?.branches.find((b) => b.name === gs.selected),
  );
  let terminal = $derived(gt.sessionOf(project.id));
  let actionError = $derived(gitCommandUi.errorOf(project.id));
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
      gitCommandUi.reset();
      gs.open(id).then(() => gs.loadPrs(project.githubEnabled));
      ps.load(id);
    });
    const timer = setInterval(() => untrack(refresh), REFRESH_MS);
    const off = gt.onIdle((ended) => ended === id && untrack(refresh));
    return () => (clearInterval(timer), off());
  });
  $effect(() => {
    const id = project.id;
    const snap = gs.snapshot;
    untrack(() =>
      gs.projectId === id && snap ? void gw.load(id, snap.repo) : gw.clear(),
    );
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
  <GitToolbar
    githubEnabled={project.githubEnabled}
    onrefresh={refresh}
    oncleanup={() => (cleaning = true)}
  />
  {#if gs.snapshot}<GitActions {project} />{/if}
  {#if gs.error}<p class="error">{gs.error}</p>{/if}
  {#if actionError}
    <p class="error" role="alert">
      {actionError}
      <button onclick={() => gitCommandUi.dismissError(project.id)}>
        Dismiss
      </button>
    </p>
  {/if}
  {#if gs.snapshot?.dirty}
    <p class="note">
      {repoLabel(gs.repo)} has uncommitted changes in its own folder.
    </p>
  {/if}
  {#each gs.snapshot?.warnings ?? [] as w (w)}<p class="note">{w}</p>{/each}
  {#if gs.prWarning}<p class="note">{gs.prWarning}</p>{/if}
  {#if gs.snapshot}<MergeQueue branches={gs.snapshot.branches} />{/if}
  {#if cleaning}<CleanupDialog onclose={() => (cleaning = false)} />{/if}
  {#if gitCommandUi.pending}
    <GitCommandDialog item={gitCommandUi.pending} />
  {/if}
  <div class="main">
    <div class="list">
      {#if gs.snapshot}
        {#if gs.mode === "graph"}
          <GitGraph commits={gs.graph} snapshot={gs.snapshot} />
        {:else}
          <BranchTree snapshot={gs.snapshot} />
        {/if}
      {:else if !gs.error}
        <p class="empty">Reading branches…</p>
      {/if}
    </div>
    {#if selected}<BranchDetail branch={selected} {project} />{/if}
  </div>
  {#if terminal}<GitTerminal session={terminal} />{/if}
</div>

<style>
  .git,
  .main {
    flex: 1;
    min-height: 0;
    display: flex;
  }
  .git {
    flex-direction: column;
    gap: 8px;
    padding: 12px 16px 0;
  }
  .note,
  .error {
    margin: 0;
    font-size: 12px;
  }
  .note {
    padding: 6px 10px;
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .main {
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
