<script lang="ts">
  import TerminalPane from "$lib/components/terminal/TerminalPane.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import CloseButton from "$lib/components/workspace/CloseButton.svelte";
  import ExitedBar from "$lib/components/workspace/ExitedBar.svelte";
  import { gitTerminalStore as gt } from "$lib/stores/gitTerminal.svelte";
  import { plansStore as ps } from "$lib/stores/plans.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { flashFrame, terminalFlash } from "$lib/stores/terminalFlash.svelte";
  import type { SessionInfo } from "$lib/types";

  let { session }: { session: SessionInfo } = $props();

  function move() {
    ss.undock(session.id);
    ps.showTerminal(session.id);
  }

  // "Show terminal" on a collapsed Git terminal opens it.
  $effect(() => {
    if (terminalFlash.id === session.id) gt.collapsed = false;
  });
</script>

<section
  class="terminal"
  aria-label="Git terminal"
  {@attach flashFrame(session.id)}
>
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
    <CloseButton {session} />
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
