<script lang="ts">
  import { closeOrchestrator } from "$lib/components/layout/confirm-dialog.svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { closeAction } from "$lib/logic/closeTerminal";
  import { sessionsStore as ss } from "$lib/stores/sessions.svelte";
  import type { SessionInfo } from "$lib/types";

  let { session }: { session: SessionInfo } = $props();

  let armed = $state(false);
  let stop = $derived(armed && session.status === "running");

  $effect(() => {
    if (!armed) return;
    const timer = setTimeout(() => (armed = false), 3000);
    return () => clearTimeout(timer);
  });

  async function click(e: MouseEvent & { currentTarget: HTMLButtonElement }) {
    const action = closeAction(session, armed);
    if (action === "arm") {
      // Blur takes "Stop?" back, so the button has to hold the focus.
      e.currentTarget.focus();
      armed = true;
    } else if (action === "ask") await closeOrchestrator(session);
    else await ss.close(session.id);
  }
</script>

<button
  class:stop
  title={stop ? "Press again to close" : "Close"}
  aria-label={stop ? `Stop? Press again to close ${session.title}` : "Close"}
  onclick={click}
  onblur={() => (armed = false)}
  onkeydown={(e) => e.repeat && e.preventDefault()}
  ondblclick={(e) => e.stopPropagation()}
>
  {#if stop}Stop?{:else}<Icon name="close" />{/if}
</button>

<style>
  button {
    display: grid;
    place-items: center;
    min-width: 26px;
    height: 26px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-muted);
  }
  button:hover,
  button.stop {
    background: var(--danger-bg);
    color: var(--danger);
  }
  button.stop {
    padding: 0 8px;
    font-size: 12px;
    font-weight: 600;
  }
</style>
