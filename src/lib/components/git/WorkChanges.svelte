<script lang="ts">
  import { untrack } from "svelte";
  import { actionState, repoFolder } from "$lib/logic/gitActions";
  import type { GitAction, GitInput } from "$lib/logic/gitCommands";
  import { repoLabel } from "$lib/logic/repos";
  import * as wf from "$lib/logic/workFiles";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { Project } from "$lib/types";
  import CommitForm from "./CommitForm.svelte";
  import WorkButtons from "./WorkButtons.svelte";
  import WorkFileList from "./WorkFileList.svelte";
  import { gitCommandUi } from "./git-command.svelte";

  let { project }: { project: Project } = $props();
  let ticked = $state(new Set<string>());
  let status = $derived(
    gw.projectId === project.id && gw.repo === gs.repo ? gw.status : null,
  );
  let key = $derived(`${project.id}|${gs.repo}`);
  let folder = $derived(repoFolder(project.path, gs.repo));
  let groups = $derived(wf.groupFiles(status?.files ?? []));
  let picked = $derived(wf.selectedFiles(groups, ticked));
  let trees = $derived(gs.snapshot?.worktrees ?? []);
  let nested = $derived(
    wf.insideBiggerRepo(
      trees.map((w) => w.path),
      folder,
    ),
  );
  let head = $derived.by((): wf.HeadMark => {
    const b = gs.snapshot?.branches.find((x) => x.isCurrent);
    return {
      branch: b?.name ?? null,
      head: b?.head ?? trees.find((w) => w.isMain)?.head ?? null,
      subject: b?.lastCommit.subject ?? null,
    };
  });
  $effect(() => {
    const now = head;
    const repo = gs.snapshot?.repo;
    untrack(() => repo === gs.repo && gw.settle(key, now));
  });
  $effect(() => {
    const g = groups;
    untrack(() => (ticked = wf.keepSelected(g, ticked)));
  });

  const st = (a: GitAction) => actionState(a, status, ss.list, folder);
  const run = (a: GitAction, input?: GitInput) =>
    void gitCommandUi.request(project, gs.repo, a, input);
  function toggle(entry: string) {
    const next = new Set(ticked);
    if (!next.delete(entry)) next.add(entry);
    ticked = next;
  }
</script>

{#if gw.error}<p class="error">{gw.error}</p>{/if}
{#if status && (status.files.length || status.stashes)}
  <section class="changes" aria-label="Changes">
    <header>
      <h3>Changes <small>{repoLabel(gs.repo)}</small></h3>
      <WorkButtons
        {st}
        {run}
        {picked}
        {nested}
        changed={status.files.length > 0}
        stashes={status.stashes}
        draft={gw.draftOf(key)}
      />
    </header>
    {#if status.files.length}
      <WorkFileList {groups} {ticked} ontoggle={toggle} />
      <CommitForm {project} draftKey={key} {head} can={st("commit")} />
    {/if}
  </section>
{/if}

<style>
  .changes {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin-bottom: 12px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  h3 {
    margin: 0 auto 0 0;
    font-size: 13px;
  }
  small {
    color: var(--text-muted);
    font-weight: 400;
  }
  .error {
    font-size: 12px;
  }
</style>
