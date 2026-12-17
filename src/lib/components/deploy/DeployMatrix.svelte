<script lang="ts">
  import type { MatrixRow } from "$lib/types";

  let { rows }: { rows: MatrixRow[] } = $props();
  let envs = $derived(rows[0]?.cells.map((c) => c.env) ?? []);
  const mark = (v: boolean | null) => (v === null ? "?" : v ? "✓" : "·");
  const hint = (v: boolean | null, b: string, e: string) =>
    v === null
      ? `The commit deployed to ${e} is not in the local repository (git fetch)`
      : v
        ? `${e} has everything in ${b}`
        : `${b} has commits ${e} does not have yet`;
</script>

{#if rows.length}
  <section>
    <h4>Which branch is where</h4>
    <div class="wrap">
      <table>
        <thead>
          <tr>
            <th></th>
            {#each envs as e (e)}<th title={e}>{e}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#each rows as r (r.branch)}
            <tr>
              <th scope="row">{r.branch}</th>
              {#each r.cells as c (c.env)}
                <td
                  class:yes={c.contains === true}
                  title={hint(c.contains, r.branch, c.env)}
                >
                  {mark(c.contains)}
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
{/if}

<style>
  h4 {
    margin: 0 0 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
  }
  .wrap {
    overflow-x: auto;
  }
  table {
    border-collapse: collapse;
    font-size: 12px;
  }
  th,
  td {
    padding: 3px 10px;
    border-bottom: 1px solid var(--border);
    white-space: nowrap;
  }
  thead th {
    max-width: 140px;
    overflow: hidden;
    text-overflow: ellipsis;
    font-weight: 500;
    color: var(--text-muted);
  }
  tbody th {
    text-align: left;
    font:
      12px "Cascadia Mono",
      Consolas,
      monospace;
  }
  td {
    text-align: center;
    color: var(--text-muted);
  }
  td.yes {
    color: var(--state-running);
    font-weight: 700;
  }
</style>
