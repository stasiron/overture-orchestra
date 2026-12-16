# Task: Login page
Status: ready
Target Branch: `feat/login`

## 1. Objective
Some text with - [ ] **Step 99:** inside a code block below.
```markdown
- [ ] **Step 99:** not a real step
```

## 3. Atomic Implementation Steps
- [x] **Step 1:** Form component `LoginForm` — `src/login/Form.svelte`, `src/login/form.ts`
  - *Agent:* claude-sonnet
  - *Depends on:* none
  - *Verify:* `npm test`
- [X] **Step 2:** API call — `src/api/login.ts`
  - *Agent:* `gemini`
  - *Depends on:* 1
- [ ] **Step 3:** Wire it up in src/app — `src/routes/+page.svelte`
  - *Agent:* claude-opus-high
  - *Depends on:* 1, 2
  - *Verify:* npm run check && npm test

## Handoff
Steps 1-2 merged.
Next: step 3.

## Notes
ignored
