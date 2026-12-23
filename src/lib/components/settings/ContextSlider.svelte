<script lang="ts">
  import {
    CONTEXT_MIN,
    CONTEXT_STEP,
    contextCaption,
    contextSliderMax,
  } from "$lib/logic/localContext";
  import type { InstalledModel } from "$lib/types";

  let {
    model,
    vramGb,
    onCommit,
  }: {
    model: InstalledModel;
    vramGb: number;
    onCommit: (context: number) => void;
  } = $props();

  // Follows the saved value; dragging overrides it until the next save.
  let value = $derived(model.context);
  let caption = $derived(contextCaption(model, value, vramGb));
</script>

<label>
  <span>Context for {model.name}</span>
  <input
    type="range"
    min={CONTEXT_MIN}
    max={contextSliderMax(model.contextMax)}
    step={CONTEXT_STEP}
    {value}
    aria-valuetext={caption.text}
    oninput={(e) => (value = e.currentTarget.valueAsNumber)}
    onchange={(e) => onCommit(e.currentTarget.valueAsNumber)}
  />
</label>
<p class="caption">{caption.text}</p>
{#each caption.warnings as w (w)}<p class="warning">{w}</p>{/each}

<style>
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 12px;
    color: var(--text-muted);
  }
  input {
    max-width: 420px;
    accent-color: var(--accent);
  }
  .caption {
    margin: 0;
    font-size: 12px;
  }
  .warning {
    margin: 0;
    font-size: 12px;
    color: var(--warning-text);
  }
</style>
