# worker notes
- Task: fix stale doc claim that nk_from_permittivity has no _propagate form.
- Plan: verify capi header, rewrite c-api.md Uncertainty propagation paragraph, grep docs/ for same claim, add CHANGELOG line.
- Run only doc-related checks, not full gate (time limit).
- Edited c-api.md paragraph + example, CHANGELOG line. Checking docs grep.
- Last: committed in 65cd217e (wip snapshot). Gate not run per session limit; doc-only diff.
