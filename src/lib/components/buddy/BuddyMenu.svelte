<script lang="ts">
  let {
    labels,
    style,
    onlearn,
    onquiet,
  }: {
    labels: Record<string, string>;
    style: string;
    onlearn: () => void;
    onquiet: () => void;
  } = $props();
</script>

<div class="menu" {style}>
  <p>{labels.hello}</p>
  <button onclick={onlearn}>{labels.openLearn}</button>
  <button onclick={onquiet}>{labels.quietHour}</button>
</div>

<style>
  .menu {
    position: fixed;
    width: 260px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px;
    pointer-events: auto;
    border: 1px solid var(--border);
    border-radius: var(--radius-lg);
    background: var(--bg-elevated);
    box-shadow: var(--shadow);
  }
  p {
    margin: 0 0 4px;
  }
</style>
