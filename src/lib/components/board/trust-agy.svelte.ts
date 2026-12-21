/** Open state and promise resolver for the "Trust step folders" dialog. */
class TrustAgyDialogState {
  projectName = $state<string | null>(null);
  private resolve: ((choice: boolean | null) => void) | null = null;

  get isOpen(): boolean {
    return this.projectName !== null;
  }

  /** Opens the dialog for `projectName` and resolves to true (Trust), false (Keep asking), or null (cancelled). */
  ask(projectName: string): Promise<boolean | null> {
    this.answer(null);
    this.projectName = projectName;
    return new Promise((res) => {
      this.resolve = res;
    });
  }

  answer(choice: boolean | null) {
    const res = this.resolve;
    this.resolve = null;
    this.projectName = null;
    res?.(choice);
  }
}

export const trustAgyDialog = new TrustAgyDialogState();
