---
name: bug-fix
description: Reproduce, diagnose and fix a defect with regression evidence
---

# Workflow

1. Restate the observable failure.
2. Locate the real execution path.
3. Produce competing hypotheses when the cause is uncertain.
4. Run the cheapest safe experiment that discriminates among hypotheses.
5. Add a regression test when practical and confirm it fails for the correct reason.
6. Implement the smallest defensible fix.
7. Run targeted tests, then surrounding verification.
8. Review the diff for scope creep.
9. Report root cause, commands, results, assumptions and residual risk.

Never weaken a test merely to make the patch pass.
