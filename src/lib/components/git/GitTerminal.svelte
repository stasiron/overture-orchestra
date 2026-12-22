<script lang="ts">
  import { confirmWarning } from "$lib/api/dialog";
  import TerminalPane from "$lib/components/terminal/TerminalPane.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import ExitedBar from "$lib/components/workspace/ExitedBar.svelte";
  import { gitTerminalStore as gt } from "$lib/stores/gitTerminal.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { SessionInfo } from "$lib/types";

  let { session }: { session: SessionInfo } = $props();

  function move() {
    ss.undock(session.id);
    ps.showTerminal(session.id);
  }

  async function close() {
    const { id, status } = session;
    if (status !== "exited") {
      const ok = await confirmWarning(
        "Stop the Git terminal? A command that is still running in it will be stopped.",
        "Close Git terminal",
      );
      if (!ok) return;
    }
    await ss.close(id);
  }
</script>

<section class="terminal" aria-label="Git terminal">
  <header>
    <button
      class="flat toggle"
      aria-expanded={!gt.collapsed}
      onclick={() => (gt.collapsed = !gt.collapsed)}
    >
      <span class="arrow" class:open={!gt.collapsed} aria-hidden="true">▸</span>
      <Icon name="terminal" size={14} /> Terminal
    </button>
    <button class="flat" onclick={move}>
      <Icon name="popout" size={14} /> Move to Terminals
    </button>
    <button
      class="flat danger"
      title="Close"
      aria-label="Close"
      onclick={close}
    >
      <Icon name="close" size={14} />
    </button>
  </header>
  <!-- Collapsed = hidden, not removed: the terminal keeps its size and scroll position. -->
  <div class="body" class:hidden={gt.collapsed}>
    {#key session.id}
      <TerminalPane
        sessionId={session.id}
        focused={ss.focusId === session.id}
      />
    {/key}
    {#if session.status === "exited"}<ExitedBar {session} />{/if}
  </div>
</section>

<style>
  .terminal {
    flex: none;
    margin: -8px -16px 0;
    border-top: 1px solid var(--border);
    background: var(--term-bg);
  }
  header {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 2px 8px;
    background: var(--bg-elevated);
  }
  .flat {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
  }
  .flat:hover {
    background: var(--bg-hover);
    color: var(--text);
  }
  .flat.danger:hover {
    background: var(--danger-bg);
    color: var(--danger);
  }
  .toggle {
    margin-right: auto;
  }
  .arrow {
    transition: transform 0.15s;
  }
  .arrow.open {
    transform: rotate(90deg);
  }
  .body {
    position: relative;
    height: clamp(140px, 30vh, 320px);
  }
  .body.hidden {
    display: none;
  }
</style>
