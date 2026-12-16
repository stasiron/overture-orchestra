<script lang="ts">
  import type { SessionInfo } from "$lib/types";

  let {
    session,
    color,
    project,
    active,
    onselect,
    onclose,
  }: {
    session: SessionInfo;
    color: string;
    project: string;
    active: boolean;
    onselect: () => void;
    onclose: () => void;
  } = $props();

  const statusLabel = $derived(
    session.status === "waiting"
      ? "Waiting for you"
      : session.status === "exited"
        ? `Exited${session.exitCode !== null ? ` (${session.exitCode})` : ""}`
        : "Running",
  );
</script>

<div
  class="tab {session.status}"
  class:active
  style="--tab-color: {color}"
  title="{project} — {session.title}: {statusLabel}"
>
  <button class="main" role="tab" aria-selected={active} onclick={onselect}>
    <span class="dot"></span>
    <span class="label">{session.title}</span>
    <span class="status" aria-label={statusLabel}></span>
  </button>
  <button class="close" aria-label="Close terminal" onclick={onclose}>×</button>
</div>

<style>
  .tab {
    display: flex;
    align-items: center;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--bg-elevated);
    flex-shrink: 0;
  }
  .tab.active {
    border-color: var(--tab-color);
    background: var(--bg-selected);
  }
  button {
    border: none;
    background: transparent;
    padding: 4px 8px;
  }
  .main {
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 220px;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--tab-color);
    flex-shrink: 0;
  }
  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .status {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--status-running);
    flex-shrink: 0;
  }
  .waiting .status {
    background: var(--status-waiting);
    animation: pulse 1s ease-in-out infinite;
  }
  .waiting {
    border-color: var(--status-waiting);
  }
  .exited .status {
    background: var(--status-exited);
  }
  .exited .label {
    color: var(--text-muted);
  }
  .close {
    padding: 4px 8px 4px 2px;
    color: var(--text-muted);
  }
  .close:hover {
    color: var(--text);
  }
  @keyframes pulse {
    50% {
      opacity: 0.25;
    }
  }
</style>
