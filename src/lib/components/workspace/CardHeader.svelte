<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import Icon from "$lib/components/ui/Icon.svelte";
  import ContextMeter from "./ContextMeter.svelte";
  import CostMeter from "./CostMeter.svelte";
  import PonytailPicker from "./PonytailPicker.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { summariesStore } from "$lib/stores/summaries.svelte";
  import { summarizeTerminal } from "$lib/stores/terminalText";
  import { usageStore } from "$lib/stores/usage.svelte";
  import type { Project, SessionInfo } from "$lib/types";

  let { session, project }: { session: SessionInfo; project?: Project } =
    $props();

  let maximized = $derived(ss.maximizedId === session.id);
  // A project without AI shows nothing of it while the local model is off.
  let canSummarize = $derived(
    summariesStore.enabled ||
      !configStore.projects.find((p) => p.id === session.projectId)?.hideAi,
  );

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

<!-- Double-click is a mouse shortcut; the Maximize button does the same. -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<header ondblclick={() => ss.toggleMaximize(session.id)}>
  <span class="status {session.status}" title={session.status}></span>
  <span class="title">{session.title}</span>
  {#if project}
    <span class="chip">{project.name}</span>
  {/if}
  {#if session.status === "waiting"}
    <span class="badge">Needs you</span>
  {/if}
  <span class="spacer"></span>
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
</header>

<style>
  header {
    height: 34px;
    flex: none;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 6px 0 12px;
    background: var(--bg-elevated);
    user-select: none;
  }
  .status {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--status-running);
    box-shadow: 0 0 0 3px
      color-mix(in srgb, var(--agent-color) 35%, transparent);
  }
  .status.waiting {
    background: var(--status-waiting);
  }
  .status.exited {
    background: var(--status-exited);
  }
  .title {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .chip,
  .badge {
    font-size: 11px;
    padding: 1px 8px;
    border-radius: 999px;
    white-space: nowrap;
  }
  .chip {
    background: var(--bg-selected);
    color: var(--text-muted);
  }
  .badge {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .spacer {
    flex: 1;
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
