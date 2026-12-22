<script lang="ts">
  import type { ActionState } from "$lib/logic/gitActions";
  import type { GitAction, GitInput } from "$lib/logic/gitCommands";
  import { messageFlags, NO_FILES } from "$lib/logic/gitQuote";
  import type { selectedFiles } from "$lib/logic/workFiles";

  let {
    st,
    run,
    picked,
    nested,
    changed,
    stashes,
    draft,
  }: {
    st: (a: GitAction) => ActionState;
    run: (a: GitAction, input?: GitInput) => void;
    picked: ReturnType<typeof selectedFiles>;
    /** Per-file commands would use paths from the wrong folder. */
    nested: boolean;
    changed: boolean;
    stashes: number;
    draft: string;
  } = $props();

  /** A button for the ticked files; `why` says what to tick when there are none. */
  function onPicked(a: GitAction, files: string[], why = NO_FILES) {
    const reason =
      st(a).reason ??
      (nested
        ? "This folder is inside a bigger repository: type the command yourself"
        : files.length
          ? null
          : why);
    return { reason, run: () => run(a, { files }) };
  }
  let fileButtons = $derived([
    { label: "Stage", ...onPicked("stage", picked.stage) },
    { label: "Unstage", ...onPicked("unstage", picked.unstage) },
    {
      label: "Discard…",
      ...onPicked(
        "discard",
        picked.discard,
        "Tick a changed file, not a new one",
      ),
    },
  ]);
  let stageAll = $derived(st("stageAll"));
  let stash = $derived(st("stash"));
  let pop = $derived(st("stashPop"));

  function runStash() {
    const message = messageFlags(draft).ok ? draft : "Stashed from 2O";
    run("stash", { message });
  }
</script>

{#if changed}
  <button
    disabled={!stageAll.enabled}
    title={stageAll.reason ?? "Add every change to the next commit"}
    onclick={() => run("stageAll")}
  >
    Stage all
  </button>
  {#each fileButtons as b (b.label)}
    <button
      disabled={b.reason !== null}
      title={b.reason ?? `${b.label.replace("…", "")} the ticked files`}
      onclick={b.run}
    >
      {b.label}
    </button>
  {/each}
  <button
    disabled={!stash.enabled}
    title={stash.reason ?? "Put all changes aside"}
    onclick={runStash}
  >
    Stash
  </button>
{/if}
{#if stashes}
  <button
    disabled={!pop.enabled}
    title={pop.reason ?? "Bring back the newest stash"}
    onclick={() => run("stashPop")}
  >
    Restore stash ({stashes})
  </button>
{/if}

<style>
  button {
    font-size: 12px;
  }
  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
