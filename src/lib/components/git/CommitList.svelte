<script lang="ts">
  import { actionState, repoFolder } from "$lib/logic/gitActions";
  import { ago, kindColor } from "$lib/logic/gitLabels";
  import { isMergeCommit } from "$lib/logic/workFiles";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { CommitInfo, Project } from "$lib/types";
  import { gitCommandUi } from "./git-command.svelte";

  let {
    commits,
    now,
    current,
  }: {
    commits: CommitInfo[];
    now: number;
    /** Set for the current branch only: its commits can be reverted or undone. */
    current?: { project: Project; head: string };
  } = $props();

  let folder = $derived(repoFolder(current?.project.path ?? "", gs.repo));
  let undo = $derived(actionState("undoCommit", gw.status, ss.list, folder));
  const revertState = (hash: string) =>
    actionState("revert", gw.status, ss.list, folder, {
      isMergeCommit: isMergeCommit(gs.graph, hash),
    });
</script>

<ul>
  {#each commits as c (c.hash)}
    <li title="{c.hash}&#10;{c.author}">
      <span class="kind" style="--c: {kindColor(c.kind)}">
        {c.kind ?? "—"}{c.breaking ? "!" : ""}
      </span>
      <span class="subject">{c.subject}</span>
      <small>{ago(c.timeMs, now)}</small>
      {#if current}
        {@const revert = revertState(c.hash)}
        {@const isHead = c.hash === current.head}
        <span class="actions" class:head={isHead}>
          {#if isHead}
            <button
              disabled={!undo.enabled}
              title={undo.reason ?? "Take the commit back, keep its changes"}
              onclick={() =>
                gitCommandUi.request(current.project, gs.repo, "undoCommit")}
            >
              Undo last commit…
            </button>
          {/if}
          <button
            disabled={!revert.enabled}
            title={revert.reason ?? "Make a new commit that cancels this one"}
            onclick={() =>
              gitCommandUi.request(current.project, gs.repo, "revert", {
                hash: c.hash,
              })}
          >
            Revert…
          </button>
        </span>
      {/if}
    </li>
  {/each}
</ul>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
  }
  li {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 8px;
    align-items: baseline;
  }
  .kind {
    flex: none;
    min-width: 54px;
    color: var(--c);
    font-weight: 600;
  }
  .subject {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  small {
    flex: none;
    color: var(--text-muted);
  }
  .actions {
    display: flex;
    gap: 4px;
  }
  /* The last commit keeps its buttons; older ones show them on hover or keyboard focus. */
  .actions.head {
    flex-basis: 100%;
    justify-content: flex-end;
  }
  .actions:not(.head) {
    position: absolute;
    right: 0;
    top: -2px;
    opacity: 0;
    pointer-events: none;
  }
  li:hover .actions,
  li:focus-within .actions {
    opacity: 1;
    pointer-events: auto;
  }
  button {
    padding: 0 6px;
    font-size: 11px;
  }
  button:disabled {
    color: var(--text-muted);
    cursor: not-allowed;
  }
</style>
