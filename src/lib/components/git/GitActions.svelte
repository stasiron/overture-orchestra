<script lang="ts">
  import {
    actionState,
    defaultRemote,
    pullAction,
    repoFolder,
  } from "$lib/logic/gitActions";
  import type { GitAction, GitInput } from "$lib/logic/gitCommands";
  import { autoFetchStore as af } from "$lib/stores/autoFetch.svelte";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import FetchStatus from "./FetchStatus.svelte";
  import { gitCommandUi } from "./git-command.svelte";

  let { project }: { project: Project } = $props();
  let creating = $state(false);
  let branchName = $state("");
  let folder = $derived(repoFolder(project.path, gs.repo));
  let pullKind = $derived(pullAction(gw.status));
  const st = (a: GitAction) => actionState(a, gw.status, ss.list, folder);
  const run = (a: GitAction, input?: GitInput, onRun?: () => void) =>
    gitCommandUi.request(project, gs.repo, a, input, onRun);
  let btn = $derived({
    fetch: st("fetch"),
    pull: st(pullKind),
    push: st("push"),
    newBranch: st("newBranch"),
    abort: st("abortMerge"),
  });
  const runPush = () =>
    run("push", {
      branch: gw.status?.branch,
      upstream: gw.status?.upstream,
      remote: defaultRemote(gw.status),
    });
  const cancelNew = () => {
    creating = false;
    branchName = "";
    gitCommandUi.dismissError();
  };
  async function createBranch(e: SubmitEvent) {
    e.preventDefault();
    if (await run("newBranch", { branch: branchName.trim() })) cancelNew();
  }
</script>

<div class="actions" role="toolbar" aria-label="Git actions">
  {#if gw.status}
    <span class="chip" class:detached={!gw.status.branch}>
      {gw.status.branch ?? "detached HEAD"}
    </span>
    {#if gw.status.merging}<span class="chip merging">merging</span>{/if}
  {/if}
  <button
    disabled={!btn.fetch.enabled}
    title={btn.fetch.reason ?? "Download commits and branches from the server"}
    onclick={() => run("fetch", {}, () => af.onManualFetch(project.id))}
  >
    Fetch
  </button>
  <FetchStatus projectId={project.id} />
  <button
    disabled={!btn.pull.enabled}
    title={btn.pull.reason ?? "Download server commits into your branch"}
    onclick={() => run(pullKind)}
  >
    {pullKind === "pullMerge" ? "Pull and merge" : "Pull"}
    {#if gw.status?.behind}<span class="count">↓{gw.status.behind}</span>{/if}
  </button>
  <button
    data-learn="git.push"
    disabled={!btn.push.enabled}
    title={btn.push.reason ?? "Send your commits to the server"}
    onclick={runPush}
  >
    Push
    {#if gw.status?.ahead}<span class="count">↑{gw.status.ahead}</span>{/if}
  </button>
  {#if creating}
    <form class="actions" onsubmit={createBranch}>
      <input
        type="text"
        bind:value={branchName}
        placeholder="Branch name"
        aria-label="New branch name"
        onkeydown={(e) => e.key === "Escape" && cancelNew()}
      />
      <button class="primary" type="submit" disabled={!branchName.trim()}>
        Create
      </button>
      <button type="button" onclick={cancelNew}>Cancel</button>
    </form>
  {:else}
    <button
      disabled={!btn.newBranch.enabled}
      title={btn.newBranch.reason ?? "Create and switch to a new branch"}
      onclick={() => (creating = true)}
    >
      New branch
    </button>
  {/if}
  {#if gw.status?.merging}
    <button
      class="danger"
      disabled={!btn.abort.enabled}
      title={btn.abort.reason ?? "Stop the current merge and restore files"}
      onclick={() => run("abortMerge")}
    >
      Abort merge
    </button>
  {/if}
</div>

<style>
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .chip,
  .count {
    font: 600 12px monospace;
  }
  .chip {
    padding: 3px 8px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
  }
  .detached {
    color: var(--warning-text);
    background: var(--warning-bg);
  }
  .merging {
    background: var(--danger-bg);
    color: var(--danger);
  }
  button:disabled {
    opacity: 0.45;
  }
  .count {
    margin-left: 4px;
    color: var(--accent);
  }
  input {
    width: 180px;
  }
</style>
