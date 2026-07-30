# Agent Workflow Evaluation

## Do not measure

- lines of code;
- number of agent messages;
- raw number of review comments.

## Measure

- time to verified change;
- accepted change rate;
- human interventions;
- rework rate;
- escaped defects;
- valid review findings;
- false-positive rate;
- cost per accepted task;
- rollback rate;
- unverified claims.

## Task corpus

Maintain representative historical tasks:

- small bug;
- feature;
- refactor;
- dependency upgrade;
- migration;
- security change;
- UI flow;
- documentation.

Hold repository revision, environment, prompt, permissions and evaluator constant when comparing models or harnesses.
