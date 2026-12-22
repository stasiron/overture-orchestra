<script lang="ts">
  import { actionState, repoFolder } from "$lib/logic/gitActions";
  import { ago } from "$lib/logic/gitLabels";
  import { remoteShortRef, shortRefName } from "$lib/logic/remoteBranches";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitRemoteStore as gr } from "$lib/stores/gitRemote.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import type { RemoteBranch } from "$lib/types-git-remote";
  import CommitList from "./CommitList.svelte";
  import RemoteFiles from "./RemoteFiles.svelte";
  import { gitCommandUi } from "./git-command.svelte";

  let {
    branch: b,
    base,
    project,
  }: { branch: RemoteBranch; base: string | null; project: Project } = $props();

  let now = $derived(gs.snapshot?.takenAtMs ?? Date.now());
  let folder = $derived(repoFolder(project.path, gs.repo));
  let shortRef = $derived(remoteShortRef(b));
  let isBase = $derived(base !== null && base === b.refName);
  let localInfo = $derived(
    b.local ? gs.snapshot?.branches.find((x) => x.name === b.local) : undefined,
  );
  let checkoutSt = $derived(
    localInfo
      ? actionState("switch", gw.status, ss.list, folder, { branch: localInfo })
      : actionState("checkoutRemote", gw.status, ss.list, folder),
  );
  const checkout = () =>
    gitCommandUi.request(project, gs.repo, "checkoutRemote", {
      branch: shortRef,
      local: b.local,
    });
</script>

<aside class="detail" class:wide={gr.selectedFile !== null}>
  <header>
    <h3>{shortRef}</h3>
    <button
      class="close"
      aria-label="Close branch details"
      onclick={() => gr.select(null)}
    >
      ×
    </button>
  </header>
  <p class="meta">{b.lastCommit.author} · {ago(b.lastCommit.timeMs, now)}</p>
  {#if base && !isBase}
    <p class="meta">
      vs <code>{shortRefName(base)}</code> · +{b.aheadBase} −{b.behindBase}{b.merged
        ? " · merged"
        : ""}
    </p>
  {:else if isBase}
    <p class="meta">Server default branch</p>
  {/if}
  {#if b.local}
    <p class="meta">Local branch: <code>{b.local}</code></p>
  {/if}
  <div class="actions">
    <button
      disabled={!checkoutSt.enabled}
      title={checkoutSt.reason ??
        (b.local
          ? `Switch to local branch ${b.local}`
          : `Create a local branch tracking ${shortRef}`)}
      onclick={checkout}
    >
      Check out
    </button>
  </div>

  <h4>
    Commits {base && !isBase ? `not in ${shortRefName(base)}` : ""} ({gr.commits
      .length})
  </h4>
  {#if gr.detailLoading && gr.commits.length === 0}
    <p class="meta">Loading…</p>
  {:else}
    <CommitList commits={gr.commits} {now} />
  {/if}

  {#if gr.diff}<RemoteFiles diff={gr.diff} />{/if}
</aside>

<style>
  .detail {
    width: 380px;
    flex: none;
    overflow-y: auto;
    padding: 14px 16px;
    border-left: 1px solid var(--border);
    background: var(--bg-sidebar);
  }
  .detail.wide {
    width: min(560px, 55%);
  }
  header {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }
  h3 {
    margin: 0;
    font:
      600 14px "Cascadia Mono",
      Consolas,
      monospace;
    overflow-wrap: anywhere;
  }
  h4 {
    margin: 14px 0 6px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .close {
    padding: 0 8px;
  }
  .meta {
    margin: 6px 0 0;
    font-size: 12px;
    color: var(--text-muted);
  }
  .actions {
    margin-top: 10px;
  }
  .actions button {
    font-size: 12px;
  }
  .actions button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
