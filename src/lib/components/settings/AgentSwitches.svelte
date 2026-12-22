<script lang="ts">
  import { toggleEffort } from "$lib/logic/agents";

  let {
    label,
    enabled = $bindable(),
    levels,
    disabledEfforts = $bindable(),
  }: {
    label: string;
    enabled: boolean;
    levels: string[];
    disabledEfforts: string[];
  } = $props();

  let activeCount = $derived(
    levels.filter((l) => !disabledEfforts.includes(l)).length,
  );
  const hint = (l: string, off: boolean, locked: boolean) =>
    locked
      ? "At least one level must stay turned on"
      : `${off ? "Turn on" : "Turn off"} level ${l}`;
  const toggle = (l: string) =>
    (disabledEfforts = toggleEffort(levels, disabledEfforts, l));
</script>

<div class="switches">
  <div class="head">
    <strong>{label || "Agent"}</strong>
    <label
      class="toggle"
      title={enabled ? "Turn off this agent" : "Turn on this agent"}
    >
      <input type="checkbox" bind:checked={enabled} />
      <span class="track"><span class="thumb"></span></span>
      <span class="state">{enabled ? "On" : "Off"}</span>
    </label>
  </div>
  {#if levels.length > 0}
    <div class="pills" role="group" aria-label="Enabled levels">
      <span class="caption">Active levels</span>
      {#each levels as l (l)}
        {@const off = disabledEfforts.includes(l)}
        {@const locked = !off && activeCount <= 1}
        <button
          type="button"
          class="pill"
          class:on={!off}
          class:locked
          aria-pressed={!off}
          aria-disabled={locked}
          title={hint(l, off, locked)}
          onclick={() => !locked && toggle(l)}
        >
          {l}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .switches {
    grid-column: span 5;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding-bottom: 6px;
    border-bottom: 1px solid var(--border);
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  strong {
    font-size: 14px;
    color: var(--text);
  }
  .toggle,
  .caption {
    font-size: 12px;
    color: var(--text-muted);
  }
  .toggle {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    user-select: none;
  }
  .toggle input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .track {
    width: 32px;
    height: 18px;
    padding: 2px;
    border-radius: 999px;
    background: var(--input-bg);
    border: 1px solid var(--border);
    display: inline-flex;
    align-items: center;
  }
  .toggle input:checked + .track {
    background: color-mix(in srgb, var(--agent-color) 70%, var(--bg-elevated));
    border-color: var(--agent-color);
  }
  .thumb {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: var(--text);
    transition: transform 0.15s;
  }
  .toggle input:checked + .track .thumb {
    transform: translateX(14px);
  }
  .pills {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .pill {
    padding: 2px 10px;
    border-radius: 999px;
    font-size: 12px;
    background: var(--input-bg);
    color: var(--text-muted);
    opacity: 0.55;
    text-decoration: line-through;
  }
  .pill.on {
    background: color-mix(in srgb, var(--agent-color) 18%, var(--bg-elevated));
    border-color: var(--agent-color);
    color: var(--text);
    opacity: 1;
    text-decoration: none;
  }
  .pill.locked {
    cursor: not-allowed;
  }
</style>
