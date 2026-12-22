<script lang="ts">
  import {
    actionState,
    mergeBaseTarget,
    repoFolder,
  } from "$lib/logic/gitActions";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { BranchInfo, Project } from "$lib/types";
  import { gitCommandUi } from "./git-command.svelte";

  let { branch: b, project }: { branch: BranchInfo; project: Project } =
    $props();

  let folder = $derived(repoFolder(project.path, gs.repo));
  let mergeTarget = $derived(
    b.isCurrent ? mergeBaseTarget(b, gs.snapshot?.branches ?? []) : null,
  );
  let switchSt = $derived(
    actionState("switch", gw.status, ss.list, folder, { branch: b }),
  );
  let mergeSt = $derived(actionState("mergeBase", gw.status, ss.list, folder));
  let abortSt = $derived(actionState("abortMerge", gw.status, ss.list, folder));
  let visible = $derived(
    !b.isCurrent || mergeTarget !== null || Boolean(gw.status?.merging),
  );
</script>

{#if visible}
  <div class="branch-actions">
    {#if !b.isCurrent}
      <button
        disabled={!switchSt.enabled}
        title={switchSt.reason ?? `Switch to ${b.name}`}
        onclick={() =>
          gitCommandUi.request(project, gs.repo, "switch", { branch: b.name })}
      >
        Switch to this branch
      </button>
    {/if}
    {#if b.isCurrent && mergeTarget}
      <button
        disabled={!mergeSt.enabled}
        title={mergeSt.reason ?? `Merge ${mergeTarget} into ${b.name}`}
        onclick={() =>
          gitCommandUi.request(project, gs.repo, "mergeBase", {
            branch: mergeTarget,
          })}
      >
        Merge {mergeTarget} into this branch
      </button>
    {/if}
    {#if b.isCurrent && gw.status?.merging}
      <button
        class="danger"
        disabled={!abortSt.enabled}
        title={abortSt.reason ?? "Stop the current merge and restore files"}
        onclick={() => gitCommandUi.request(project, gs.repo, "abortMerge")}
      >
        Abort merge
      </button>
    {/if}
  </div>
{/if}

<style>
  .branch-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
  button {
    font-size: 12px;
  }
  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
