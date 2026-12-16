<script lang="ts">
  import "@xterm/xterm/css/xterm.css";
  import { onMount } from "svelte";
  import { Terminal } from "@xterm/xterm";
  import { FitAddon } from "@xterm/addon-fit";
  import {
    onSessionOutput,
    sessionResize,
    sessionSnapshot,
    sessionWrite,
  } from "$lib/api/sessions";

  let {
    sessionId,
    color,
    focused = false,
  }: { sessionId: string; color: string; focused?: boolean } = $props();

  let host: HTMLDivElement;
  let term: Terminal | undefined;

  function cssVar(name: string): string {
    return getComputedStyle(document.documentElement)
      .getPropertyValue(name)
      .trim();
  }

  $effect(() => {
    if (focused) term?.focus();
  });

  onMount(() => {
    const id = sessionId;
    const t = new Terminal({
      fontFamily: '"Cascadia Mono", Consolas, monospace',
      fontSize: 13,
      cursorBlink: true,
      scrollback: 5000,
      windowsPty: { backend: "conpty" },
      theme: {
        background: cssVar("--term-bg"),
        foreground: cssVar("--term-fg"),
        cursor: cssVar("--term-cursor"),
        selectionBackground: cssVar("--term-selection"),
      },
    });
    term = t;
    const fit = new FitAddon();
    t.loadAddon(fit);
    t.open(host);

    let lastSize = "";
    let frame = 0;
    const refit = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        if (host.clientWidth === 0 || host.clientHeight === 0) return;
        fit.fit();
        const size = `${t.cols}x${t.rows}`;
        if (size === lastSize) return;
        lastSize = size;
        sessionResize(id, t.cols, t.rows).catch(() => {});
      });
    };
    const observer = new ResizeObserver(refit);
    observer.observe(host);

    // History first, then live output. Output that arrives while the snapshot
    // loads is already part of it, so it is dropped rather than shown twice.
    let live = false;
    const unlisten = onSessionOutput((e) => {
      if (live && e.id === id) t.write(e.data);
    });
    sessionSnapshot(id)
      .then((snap) => {
        if (snap) t.write(snap);
      })
      .finally(() => {
        live = true;
        refit();
        if (focused) t.focus();
      });

    const input = t.onData((data) => {
      sessionWrite(id, data).catch(() => {});
    });

    return () => {
      cancelAnimationFrame(frame);
      observer.disconnect();
      input.dispose();
      unlisten.then((off) => off());
      t.dispose();
      term = undefined;
    };
  });
</script>

<div class="pane" style="--pane-color: {color}">
  <div class="host" bind:this={host}></div>
</div>

<style>
  .pane {
    height: 100%;
    min-height: 0;
    border: 1px solid var(--pane-color);
    border-radius: var(--radius);
    background: var(--term-bg);
    padding: 4px 0 0 6px;
    overflow: hidden;
  }
  .host {
    height: 100%;
    width: 100%;
  }
</style>
