<script lang="ts">
  let {
    external = $bindable(),
    error,
    ready,
    busy,
    showExternal = true,
    oncancel,
  }: {
    external: boolean;
    error: string | null;
    ready: boolean;
    busy: boolean;
    showExternal?: boolean;
    oncancel: () => void;
  } = $props();
</script>

<footer>
  {#if showExternal}
    <div class="segmented" role="group" aria-label="Open in">
      {#each [false, true] as ext (ext)}
        <button
          type="button"
          class:on={external === ext}
          onclick={() => (external = ext)}
        >
          {ext ? "Windows Terminal" : "In 2O"}
        </button>
      {/each}
    </div>
  {/if}
  {#if error}<span class="error" role="alert">{error}</span>{/if}
  <span class="spacer"></span>
  <button type="button" onclick={oncancel}>Cancel</button>
  <button class="primary" type="submit" disabled={!ready || busy}>
    Start <kbd>Ctrl+Enter</kbd>
  </button>
</footer>

<style>
  footer {
    margin-top: 12px;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .spacer {
    flex: 1;
  }
  .error {
    color: var(--danger);
    font-size: 12px;
  }
</style>
