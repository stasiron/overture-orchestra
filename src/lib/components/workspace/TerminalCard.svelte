<script lang="ts">
  import TerminalPane from "$lib/components/terminal/TerminalPane.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import { flashFrame } from "$lib/stores/terminalFlash.svelte";
  import type { SessionInfo } from "$lib/types";
  import CardHeader from "./CardHeader.svelte";
  import ExitedBar from "./ExitedBar.svelte";
  import TerminalSummary from "./TerminalSummary.svelte";

  let {
    session,
    showProject,
    span = 1,
    hidden = false,
  }: {
    session: SessionInfo;
    showProject: boolean;
    span?: number;
    hidden?: boolean;
  } = $props();

  let project = $derived(
    configStore.config?.projects.find((p) => p.id === session.projectId),
  );
  let agent = $derived(
    configStore.config?.agents.find((a) => a.id === session.agentId),
  );
</script>

<article
  class="card"
  class:waiting={session.status === "waiting"}
  class:hidden
  data-learn="session.{session.id}"
  {@attach flashFrame(session.id)}
  style="grid-column: span {span}; --agent-color: {agent?.color ??
    'var(--text-muted)'}; --card-project: {project?.color ?? 'var(--border)'}"
>
  <CardHeader {session} project={showProject ? project : undefined} />
  <TerminalSummary {session} />
  <div class="body">
    <TerminalPane sessionId={session.id} focused={ss.focusId === session.id} />
    {#if session.status === "exited"}
      <ExitedBar {session} />
    {/if}
  </div>
</article>

<style>
  .card {
    display: flex;
    flex-direction: column;
    min-height: 0;
    min-width: 0;
    background: var(--term-bg);
    border: 1px solid var(--border);
    border-top: 2px solid var(--card-project);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }
  .card.waiting {
    border-color: var(--status-waiting);
    box-shadow: 0 0 0 3px var(--waiting-glow);
  }
  .card.hidden {
    display: none;
  }
  .body {
    position: relative;
    flex: 1;
    min-height: 0;
  }
</style>
