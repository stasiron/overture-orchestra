<script lang="ts">
  import { untrack } from "svelte";
  import { isNotGitRepo } from "$lib/logic/cloneName";
  import { defaultGraphScope } from "$lib/logic/remoteBranches";
  import { autoFetchStore as af } from "$lib/stores/autoFetch.svelte";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";
  import { gitTerminalStore as gt } from "$lib/stores/gitTerminal.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import CleanupDialog from "./CleanupDialog.svelte";
  import GitActions from "./GitActions.svelte";
  import GitBody from "./GitBody.svelte";
  import GitCommandDialog from "./GitCommandDialog.svelte";
  import GitTerminal from "./GitTerminal.svelte";
  import GitToolbar from "./GitToolbar.svelte";
  import MergeQueue from "./MergeQueue.svelte";
  import { gitCommandUi as gc } from "./git-command.svelte";

  let { project }: { project: Project } = $props();
  let cleaning = $state(false);
  const refresh = () => gs.refresh(true, project.githubEnabled);
  const open = () => (
    gs
      .open(project.id, defaultGraphScope(project.hideAi) === "all")
      .then(() => gs.loadPrs(project.githubEnabled)),
    ps.load(project.id)
  );
  let terminal = $derived(gt.sessionOf(project.id));
  let actionError = $derived(gc.errorOf(project.id));
  let notCloned = $derived(!gs.snapshot && isNotGitRepo(gs.error));
  let exitedTasks = $derived(
    ss.list.filter(
      (s) =>
        s.projectId === project.id &&
        s.kind === "task" &&
        s.status === "exited",
    ).length,
  );
  $effect(() => {
    const id = project.id;
    untrack(() => (gc.reset(), open()));
    const timer = setInterval(() => untrack(refresh), 30_000);
    const offIdle = gt.onIdle(
      (e) => e === id && untrack(gs.snapshot ? refresh : open),
    );
    const offFetch = af.onFetched(
      (e) => e === id && untrack(() => gs.snapshot && refresh()),
    );
    return () => (clearInterval(timer), offIdle(), offFetch());
  });
  $effect(() => {
    const id = project.id;
    const snap = gs.snapshot;
    untrack(() => {
      if (gs.projectId === id && snap) {
        void gw.load(id, snap.repo);
        void gr.load(id, snap.repo);
      } else {
        gw.clear();
        gr.clear();
      }
    });
  });
  $effect(() => {
    if (gs.selected) untrack(() => void gr.select(null));
  });
  let seenExits = -1;
  $effect(() => {
    const n = exitedTasks;
    untrack(
      () => (seenExits >= 0 && n > seenExits && refresh(), (seenExits = n)),
    );
  });
</script>

<div class="git">
  <GitToolbar
    githubEnabled={project.githubEnabled}
    onrefresh={refresh}
    oncleanup={() => (cleaning = true)}
  />
  {#if gs.snapshot}<GitActions {project} />{/if}
  {#if gs.error && !notCloned}<p class="error">{gs.error}</p>{/if}
  {#if actionError}
    <p class="error" role="alert">
      {actionError}
      <button onclick={() => gc.dismissError(project.id)}>Dismiss</button>
    </p>
  {/if}
  {#each gs.snapshot?.warnings ?? [] as w (w)}<p class="note">{w}</p>{/each}
  {#if gs.prWarning}<p class="note">{gs.prWarning}</p>{/if}
  {#if gs.snapshot}<MergeQueue branches={gs.snapshot.branches} />{/if}
  {#if cleaning}<CleanupDialog onclose={() => (cleaning = false)} />{/if}
  {#if gc.pending}<GitCommandDialog item={gc.pending} />{/if}
  <GitBody {project} {notCloned} running={terminal?.status === "running"} />
  {#if terminal}<GitTerminal session={terminal} />{/if}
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
</style>
