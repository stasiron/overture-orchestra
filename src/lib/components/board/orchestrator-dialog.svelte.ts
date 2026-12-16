/** Open state of the "Start orchestrator" dialog. */
class OrchestratorDialog {
  isOpen = $state(false);
  open() {
    this.isOpen = true;
  }
  close() {
    this.isOpen = false;
  }
}

export const orchestratorDialog = new OrchestratorDialog();
