<script lang="ts">
  import type { FileGroup } from "$lib/logic/workFiles";

  let {
    groups,
    ticked,
    ontoggle,
  }: {
    groups: FileGroup[];
    ticked: Set<string>;
    ontoggle: (key: string) => void;
  } = $props();
</script>

<div class="files">
  {#each groups as g (g.id)}
    <h4 class={g.id}>{g.title} ({g.entries.length})</h4>
    <ul>
      {#each g.entries as e (e.key)}
        <li>
          <label>
            <input
              type="checkbox"
              checked={ticked.has(e.key)}
              onchange={() => ontoggle(e.key)}
            />
            <span class="letter {g.id}" class:deleted={e.letter === "D"}>
              {e.letter}
            </span>
            <code>{e.oldPath ? `${e.oldPath} → ${e.path}` : e.path}</code>
          </label>
        </li>
      {/each}
    </ul>
  {/each}
</div>

<style>
  .files {
    max-height: 30vh;
    overflow-y: auto;
    font-size: 12px;
  }
  h4 {
    margin: 6px 0 2px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 1px 4px;
    border-radius: var(--radius);
    cursor: pointer;
  }
  label:hover {
    background: var(--bg-hover);
  }
  input {
    margin: 0;
  }
  .letter {
    width: 10px;
    text-align: center;
    font-weight: 700;
    color: var(--warning-text);
  }
  .letter.staged,
  .letter.new {
    color: var(--status-running);
  }
  h4.conflict,
  .letter.conflict,
  .letter.deleted {
    color: var(--danger);
  }
  code {
    min-width: 0;
    overflow-wrap: anywhere;
  }
</style>
