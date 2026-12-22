<script lang="ts">
  import { configStore } from "$lib/stores/config.svelte";
  import * as gc from "./git-command.svelte";

  let { item }: { item: gc.PendingGitCommand } = $props();
  let dontExplain = $state(false);
  let lessonsOn = $derived(configStore.config?.ui.gitLessons ?? true);
  let isDanger = $derived(item.lesson.risk === "danger");
  const ui = gc.gitCommandUi;
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && ui.cancel()} />

<div
  class="overlay"
  role="presentation"
  onclick={(e) => e.target === e.currentTarget && ui.cancel()}
>
  <div
    class="dialog"
    role="dialog"
    aria-modal="true"
    aria-label={item.lesson.title}
  >
    <header>
      <h2>{item.lesson.title}</h2>
      <span class="risk {item.lesson.risk}">
        {gc.RISK_LABELS[item.lesson.risk]}
      </span>
    </header>
    <pre class="cmd"><code>{item.command}</code></pre>
    <dl class="lesson">
      {#each gc.lessonRows(item.lesson) as [label, text], i (label)}
        <dt>{label}</dt>
        <dd class:warn={isDanger && i === 2}>{text}</dd>
      {/each}
    </dl>
    {#if lessonsOn}
      <label class="skip">
        <input type="checkbox" bind:checked={dontExplain} />
        Don't explain again{isDanger ? " (dangerous commands still ask)" : ""}
      </label>
    {/if}
    <footer>
      <button onclick={() => ui.cancel()} disabled={ui.busy}>Cancel</button>
      <button
        class={isDanger ? "danger-run" : "primary"}
        onclick={() => ui.confirm(dontExplain)}
        disabled={ui.busy}
      >
        Run
      </button>
    </footer>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: start center;
    padding-top: 12vh;
    background: var(--overlay);
  }
  .dialog,
  .lesson {
    display: flex;
    flex-direction: column;
  }
  .dialog {
    width: min(560px, 92vw);
    gap: 12px;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
  }
  header,
  footer,
  .skip {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  header {
    justify-content: space-between;
  }
  footer {
    justify-content: flex-end;
  }
  h2,
  .cmd,
  .lesson,
  dd {
    margin: 0;
  }
  .risk,
  dt,
  .skip {
    font-size: 12px;
    color: var(--text-muted);
  }
  .risk {
    font-weight: 600;
    padding: 2px 8px;
    border-radius: var(--radius);
    background: var(--bg-elevated);
  }
  .safe {
    color: var(--meter-ok);
  }
  .changes {
    background: var(--warning-bg);
    color: var(--warning-text);
  }
  .danger,
  .danger-run {
    background: var(--danger-bg);
    color: var(--danger);
    border-color: var(--danger);
    font-weight: 600;
  }
  .cmd {
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--term-bg);
    font: 12px monospace;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .lesson {
    gap: 4px;
    font-size: 13px;
  }
  dt {
    margin-top: 6px;
  }
  .warn {
    color: var(--danger);
  }
</style>
