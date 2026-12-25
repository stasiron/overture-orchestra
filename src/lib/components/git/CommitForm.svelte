<script lang="ts">
  import type { ActionState } from "$lib/logic/gitActions";
  import { gitCommand } from "$lib/logic/gitCommands";
  import type { HeadMark } from "$lib/logic/workFiles";
  import { gitStore as gs } from "$lib/stores/git.svelte";
  import { gitWorkStore as gw } from "$lib/stores/gitWork.svelte";
  import type { Project } from "$lib/types";
  import { gitCommandUi } from "./git-command.svelte";

  let {
    project,
    draftKey,
    head,
    can,
  }: {
    project: Project;
    draftKey: string;
    head: HeadMark;
    can: ActionState;
  } = $props();

  let message = $derived(gw.draftOf(draftKey));
  let built = $derived(gitCommand("commit", { message }, gs.repo));
  /** Shown under the field only for a text the command cannot take. */
  let invalid = $derived(message.trim() && !built.ok ? built.error : null);
  let reason = $derived(can.reason ?? (built.ok ? null : built.error));

  function commit(e: Event) {
    e.preventDefault();
    if (reason !== null) return;
    const [key, sent] = [draftKey, message];
    void gitCommandUi.request(
      project,
      gs.repo,
      "commit",
      { message: sent },
      () => gw.commitSent(key, head, sent),
    );
  }
</script>

<form onsubmit={commit}>
  <textarea
    rows="2"
    placeholder="Commit message (the first line is the summary)"
    aria-label="Commit message"
    value={message}
    oninput={(e) => gw.setDraft(draftKey, e.currentTarget.value)}
    onkeydown={(e) => e.key === "Enter" && e.ctrlKey && commit(e)}></textarea>
  <button
    class="primary"
    type="submit"
    data-learn="git.commit"
    disabled={reason !== null}
    title={reason ?? "Save the staged changes (Ctrl+Enter)"}
  >
    Commit
  </button>
</form>
{#if invalid}<p role="alert">{invalid}</p>{/if}

<style>
  form {
    display: flex;
    align-items: flex-end;
    gap: 8px;
  }
  textarea {
    flex: 1;
    min-width: 0;
    resize: vertical;
    font-size: 13px;
  }
  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
  p {
    margin: 0;
    font-size: 12px;
    color: var(--danger);
  }
</style>
