/** Open state of the Glossary dialog. */
class GlossaryDialogState {
  isOpen = $state(false);
  open() {
    this.isOpen = true;
  }
  close() {
    this.isOpen = false;
  }
}

export const glossaryDialog = new GlossaryDialogState();
