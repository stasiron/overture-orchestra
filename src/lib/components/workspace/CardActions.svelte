<script lang="ts">
  import { tick } from "svelte";
  import { confirmWarning } from "$lib/api/dialog";
  import { sessionWrite } from "$lib/api/sessions";
  import { promptWizard } from "$lib/components/buddy/prompt-wizard.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { learningStore } from "$lib/stores/learning.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import { summarizeTerminal } from "$lib/stores/terminalText";
  import { usageStore } from "$lib/stores/usage.svelte";
  import type { SessionInfo } from "$lib/types";
  import ContextMeter from "./ContextMeter.svelte";
  import CostMeter from "./CostMeter.svelte";
  import PonytailPicker from "./PonytailPicker.svelte";

  let { session }: { session: SessionInfo } = $props();

  let maximized = $derived(ss.maximizedId === session.id);
  // A project without AI shows nothing of it while the local model is off.
  let canSummarize = $derived(
    summariesStore.enabled ||
      !configStore.projects.find((p) => p.id === session.projectId)?.hideAi,
  );
  let canWritePrompt = $derived(
    Boolean(session.agentId) &&
      session.status !== "exited" &&
      learningStore.active(session.projectId) &&
      Boolean(learningStore.pack?.wizard),
  );

  /** Only types the prompt: the human presses Enter to send it. */
  async function typePrompt(text: string) {
    await sessionWrite(session.id, text).catch(() => {});
    ss.focusId = null;
    await tick();
    ss.focusId = session.id;
  }

  function writePrompt() {
    promptWizard.open({
      original: "",
      projectId: session.projectId,
      anchor: `session.${session.id}`,
      onuse: typePrompt,
    });
  }

  async function close() {
    if (session.status !== "exited") {
      const ok = await confirmWarning(
        `Stop "${session.title}"? The program in this terminal will be closed.`,
        "Close terminal",
      );
      if (!ok) return;
    }
    await ss.close(session.id);
  }
</script>

{#if canWritePrompt}
  <button
    class="prompt-btn"
    title="Write a prompt with the wizard (press Enter to send it)"
    onclick={writePrompt}
    ondblclick={(e) => e.stopPropagation()}
  >
    Write a prompt
  </button>
{/if}
<PonytailPicker {session} />
{#if usageStore.bySession[session.id]}
  <CostMeter report={usageStore.bySession[session.id]} />
  <ContextMeter report={usageStore.bySession[session.id]} />
{/if}
{#if canSummarize}
  <button
    class="icon"
    title="Summary"
    aria-label="Summary"
    onclick={() => summarizeTerminal(session)}
    ondblclick={(e) => e.stopPropagation()}
  >
    <Icon name="summary" />
  </button>
{/if}
<button
  class="icon"
  title="Continue in Windows Terminal"
  onclick={() => ss.popOut(session.id)}
>
  <Icon name="popout" />
</button>
<button
  class="icon"
  title={maximized ? "Back to grid" : "Maximize"}
  onclick={() => ss.toggleMaximize(session.id)}
>
  <Icon name={maximized ? "restore" : "maximize"} />
</button>
<button class="icon danger" title="Close" onclick={close}>
  <Icon name="close" />
</button>

<style>
  .prompt-btn {
    padding: 1px 6px;
    font-size: 11px;
    color: var(--text-muted);
    white-space: nowrap;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-muted);
  }
  .icon:hover {
    background: var(--bg-hover);
    color: var(--text);
  }
  .icon.danger:hover {
    background: var(--danger-bg);
    color: var(--danger);
  }
</style>
