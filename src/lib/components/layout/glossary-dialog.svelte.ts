import {
  findGlossaryEntry,
  parseGlossary,
  type GlossaryEntry,
} from "$lib/logic/glossary";
import { configStore } from "$lib/stores/config.svelte";

/** Open state and shared entries for the Glossary side panel. */
class GlossaryDialogState {
  isOpen = $state(false);
  focusTerm = $state<string | null>(null);
  focusSeq = $state(0);
  entries = $derived(
    parseGlossary(configStore.config?.orchestrator.instructionsTemplate ?? ""),
  );

  open() {
    this.focusTerm = null;
    this.isOpen = true;
  }

  openAt(term: string) {
    this.focusTerm = term;
    this.focusSeq += 1;
    this.isOpen = true;
  }

  close() {
    this.isOpen = false;
    this.focusTerm = null;
  }

  toggle() {
    if (this.isOpen) this.close();
    else this.open();
  }

  find(term: string): GlossaryEntry | undefined {
    return findGlossaryEntry(this.entries, term);
  }
}

export const glossaryDialog = new GlossaryDialogState();
