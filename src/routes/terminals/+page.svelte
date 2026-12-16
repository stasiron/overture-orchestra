<script lang="ts">
  import "../../app.css";
  import { onMount } from "svelte";
  import TerminalDock from "$lib/components/terminal/TerminalDock.svelte";
  import { configStore } from "$lib/stores/config.svelte";
  import { sessionsStore } from "$lib/stores/sessions.svelte";

  // The main window sends notifications; this one would only repeat them.
  sessionsStore.notifications = false;

  onMount(() => {
    configStore.load();
  });
</script>

<TerminalDock fill />
