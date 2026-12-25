<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { canContinue } from "$lib/logic/agents";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { SessionInfo } from "$lib/types";

  let { session }: { session: SessionInfo } = $props();

  let resumable = $derived(
    !!session.agentId &&
      session.hasHistory &&
      (!!session.conversationId || canContinue(session.provider)),
  );

  async function resume() {
    const ok = await ss.start({
      projectId: session.projectId,
      agentId: session.agentId,
      prompt: null,
      conversation: session.conversationId
        ? { mode: "resume", id: session.conversationId }
        : { mode: "continue" },
      external: false,
      cols: 120,
      rows: 30,
    });
    if (ok) ss.forget(session.id);
  }
</script>

<div class="ended" data-learn-avoid>
  <span>
    Exited{session.exitCode !== null ? ` (code ${session.exitCode})` : ""}
  </span>
  {#if resumable}
    <button class="primary" onclick={resume}>
      <Icon name="history" /> Resume conversation
    </button>
  {/if}
  <button onclick={() => ss.close(session.id)}>Dismiss</button>
</div>

<style>
  .ended {
    position: absolute;
    inset: auto 0 0 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
    background: var(--overlay);
    backdrop-filter: blur(4px);
  }
  span {
    flex: 1;
    color: var(--text-muted);
  }
  .primary {
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
</style>
