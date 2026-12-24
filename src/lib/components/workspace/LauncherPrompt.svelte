<script lang="ts">
  import PromptHelp from "$lib/components/buddy/PromptHelp.svelte";
  import {
    mutePrompts,
    promptWizard,
  } from "$lib/components/buddy/prompt-wizard.svelte";
  import { detectKind, reasons } from "$lib/logic/promptWizard";
  import { learningStore } from "$lib/stores/learning.svelte";

  let {
    prompt = $bindable(),
    projectId,
    nudged = $bindable(),
    onsendanyway,
  }: {
    prompt: string;
    projectId: string;
    nudged: boolean;
    onsendanyway: () => void;
  } = $props();

  let wizard = $derived(learningStore.pack?.wizard ?? null);
  let showNudge = $derived(
    nudged && wizard !== null && learningStore.active(projectId),
  );
  let missing = $derived.by(() => {
    if (!showNudge || !wizard) return [];
    const kind = detectKind(prompt, wizard);
    return kind ? reasons(kind, {}) : [];
  });

  function improve() {
    promptWizard.open({
      original: prompt,
      projectId,
      anchor: "new-terminal",
      onuse: (next) => {
        prompt = next;
        nudged = false;
      },
    });
  }

  function mute() {
    nudged = false;
    void mutePrompts();
  }
</script>

<!-- svelte-ignore a11y_autofocus -->
<textarea
  bind:value={prompt}
  rows="3"
  autofocus
  oninput={() => (nudged = false)}
  onkeydown={(e) =>
    e.key === "Enter" && e.ctrlKey && e.currentTarget.form?.requestSubmit()}
  placeholder="Task for the agent (optional)"></textarea>
<PromptHelp
  {projectId}
  anchor="new-terminal"
  text={prompt}
  onuse={(next) => {
    prompt = next;
    nudged = false;
  }}
/>
{#if showNudge && wizard}
  <div class="nudge" role="status">
    <p>{wizard.labels.needsHelp}</p>
    {#if missing.length > 0}
      <ul>
        {#each missing as item, i (i)}<li>{item}</li>{/each}
      </ul>
    {/if}
    <div class="actions">
      <button type="button" class="primary" onclick={improve}>
        {wizard.labels.fix}
      </button>
      <button type="button" onclick={onsendanyway}>
        {wizard.labels.sendAnyway}
      </button>
      <button type="button" onclick={mute}>
        {wizard.labels.dontAskAgain}
      </button>
    </div>
  </div>
{/if}

<style>
  textarea {
    margin-top: 6px;
    resize: vertical;
  }
  .nudge {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 10px;
    border: 1px solid var(--status-waiting);
    border-radius: var(--radius);
    background: var(--warning-bg);
    color: var(--warning-text);
    font-size: 13px;
  }
  p,
  ul {
    margin: 0;
  }
  ul {
    padding-left: 18px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 2px;
  }
</style>
