<script lang="ts">
  import { tick } from "svelte";
  import { sessionWrite } from "$lib/api/sessions";
  import { skillsEffective } from "$lib/api/skills";
  import { installedPlugin } from "$lib/logic/programs";
  import { programsStore } from "$lib/stores/programs.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";
  import { usageStore } from "$lib/stores/usage.svelte";
  import type { SessionInfo } from "$lib/types";

  let { session }: { session: SessionInfo } = $props();

  let claudeInstalled = $derived(
    session.provider === "claude" &&
      Boolean(installedPlugin("ponytail", programsStore.plugins)),
  );
  let agyInstalled = $state(false);
  $effect(() => {
    if (session.provider !== "antigravity" || session.status === "exited") {
      agyInstalled = false;
      return;
    }
    let alive = true;
    skillsEffective({ projectId: session.projectId, agentId: session.agentId })
      .then((list) => {
        if (alive) {
          agyInstalled = list.some(
            (s) =>
              s.providers.includes("antigravity") &&
              (s.name === "ponytail" ||
                s.name === "ponytail-review" ||
                s.name === "ponytail-audit"),
          );
        }
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  });

  let initialLevel = $derived(
    Object.entries(session.skills?.modes ?? {}).find(
      ([id]) => id === "ponytail" || id.startsWith("ponytail@"),
    )?.[1] ?? "",
  );
  let level = $derived(
    usageStore.bySession[session.id]?.ponytail ?? initialLevel,
  );
  let show = $derived(
    session.status !== "exited" && (claudeInstalled || agyInstalled),
  );
  let prefix = $derived(session.provider === "claude" ? "ponytail:" : "");
  const HINT = "types the command into this terminal, press Enter to send it";

  /** Only types the command: Enter could also accept a question the agent is asking. */
  async function type(command: string) {
    await sessionWrite(session.id, command).catch(() => {});
    sessionsStore.focusId = null;
    await tick();
    sessionsStore.focusId = session.id;
  }

  function choose(select: HTMLSelectElement) {
    const chosen = select.value;
    // The level changes when the human sends the command.
    select.value = level;
    void type(`/ponytail:ponytail ${chosen}`);
  }
</script>

{#if show}
  {#if claudeInstalled}
    <select
      aria-label="Ponytail level"
      title="Ponytail level: {HINT}"
      value={level}
      onchange={(e) => choose(e.currentTarget)}
      ondblclick={(e) => e.stopPropagation()}
    >
      <option value="" disabled hidden>ponytail</option>
      {#each ["off", "lite", "full", "ultra"] as l (l)}
        <option value={l}>ponytail: {l}</option>
      {/each}
    </select>
  {/if}
  <button
    title="Ponytail review of the current change: {HINT}"
    onclick={() => type(`/${prefix}ponytail-review`)}
    ondblclick={(e) => e.stopPropagation()}
  >
    Review
  </button>
  <button
    title="Ponytail audit of the whole repository: {HINT}"
    onclick={() => type(`/${prefix}ponytail-audit`)}
    ondblclick={(e) => e.stopPropagation()}
  >
    Audit
  </button>
{/if}

<style>
  select,
  button {
    padding: 1px 6px;
    font-size: 11px;
    color: var(--text-muted);
  }
</style>
