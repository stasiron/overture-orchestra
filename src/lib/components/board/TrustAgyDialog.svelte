<script lang="ts">
  import { trustAgyDialog as dlg } from "./trust-agy.svelte";
</script>

<svelte:window
  onkeydown={(e) => e.key === "Escape" && dlg.isOpen && dlg.answer(null)}
/>

{#if dlg.isOpen}
  <div
    class="overlay"
    role="presentation"
    onclick={(e) => e.target === e.currentTarget && dlg.answer(null)}
  >
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-label="Trust step folders in Antigravity?"
    >
      <h2>Trust step folders in Antigravity?</h2>
      <p>
        Antigravity asks to trust every new step folder. Trust the step folders
        of <strong>{dlg.projectName}</strong> for sessions started by 2O?
      </p>
      <footer>
        <button type="button" onclick={() => dlg.answer(false)}>
          Keep asking
        </button>
        <!-- svelte-ignore a11y_autofocus -->
        <button
          class="primary"
          type="button"
          autofocus
          onclick={() => dlg.answer(true)}
        >
          Trust
        </button>
      </footer>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: start center;
    padding-top: 12vh;
    background: var(--overlay);
    backdrop-filter: blur(3px);
  }
  .dialog {
    width: min(480px, 92vw);
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px 20px;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-sidebar);
    box-shadow: var(--shadow);
  }
  h2 {
    margin: 0;
    font-size: 18px;
  }
  p {
    margin: 0;
    color: var(--text-muted);
  }
  strong {
    color: var(--text);
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }
</style>
