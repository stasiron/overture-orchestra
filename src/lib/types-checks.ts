/** Mirrors Rust `CheckMark`; the map key is `<plan.id>|<check.id>`. */
export interface CheckMark {
  done: boolean;
  note: string;
  /** Text of the check when it was marked; differs from the plan = changed. */
  text: string;
  atMs: number;
}
