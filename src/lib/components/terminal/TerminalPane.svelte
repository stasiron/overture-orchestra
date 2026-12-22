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
  import { IMAGE_PASTE_KEY, keyAction } from "$lib/logic/terminalKeys";
  import { bufferText } from "$lib/logic/terminalText";
  import { registerTerminalText } from "$lib/stores/terminalText";

  let { sessionId, focused = false }: { sessionId: string; focused?: boolean } =
    $props();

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
    const unregister = registerTerminalText(id, () =>
      bufferText(t.buffer.active),
    );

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
    // Clipboard keys: returning false lets the browser paste (xterm sends the text itself).
    t.attachCustomKeyEventHandler((e) => {
      const action = keyAction(e, t.hasSelection());
      if (action === "copy") {
        navigator.clipboard?.writeText(t.getSelection()).catch(() => {});
        t.clearSelection();
      }
      return action === "pass";
    });
    // No text in the clipboard (an image): the agent reads it itself on Ctrl+V.
    const onPaste = (e: ClipboardEvent) => {
      if (!e.clipboardData?.getData("text"))
        sessionWrite(id, IMAGE_PASTE_KEY).catch(() => {});
    };
    host.addEventListener("paste", onPaste, true);

    return () => {
      unregister();
      cancelAnimationFrame(frame);
      observer.disconnect();
      input.dispose();
      host.removeEventListener("paste", onPaste, true);
      unlisten.then((off) => off());
      t.dispose();
      term = undefined;
    };
  });
</script>

<div class="pane">
  <div class="host" bind:this={host}></div>
</div>

<style>
  .pane {
    height: 100%;
    min-height: 0;
    background: var(--term-bg);
    padding: 6px 0 0 10px;
    overflow: hidden;
  }
  .host {
    height: 100%;
    width: 100%;
  }
</style>
