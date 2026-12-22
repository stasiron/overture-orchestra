<script lang="ts">
  let { onadd, onclone }: { onadd: () => void; onclone: () => void } = $props();
  let open = $state(false);
  let wrap: HTMLDivElement | undefined = $state();

  function pick(fn: () => void) {
    open = false;
    fn();
  }
</script>

<svelte:window
  onkeydown={(e) => open && e.key === "Escape" && (open = false)}
  onclick={(e) =>
    open && wrap && !wrap.contains(e.target as Node) && (open = false)}
/>

<div class="add-wrap" bind:this={wrap}>
  <button
    class="add"
    title="Add project"
    aria-label="Add project"
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    +
  </button>
  {#if open}
    <div class="menu" role="menu">
      <button role="menuitem" onclick={() => pick(onadd)}>Add folder…</button>
      <button role="menuitem" onclick={() => pick(onclone)}>
        Clone from address…
      </button>
    </div>
  {/if}
</div>

<style>
  .add-wrap {
    position: relative;
  }
  button.add {
    width: 26px;
    height: 26px;
    padding: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 18px;
    line-height: 1;
    border: 1px solid var(--border);
    background: var(--bg-elevated);
  }
  .menu {
    position: absolute;
    right: 0;
    top: calc(100% + 4px);
    z-index: 20;
    min-width: 170px;
    padding: 4px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg-elevated);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
  }
  .menu button {
    border: none;
    background: transparent;
    padding: 6px 10px;
    font-size: 13px;
    text-align: left;
    border-radius: 4px;
  }
  .menu button:hover {
    background: var(--bg-hover);
  }
</style>
