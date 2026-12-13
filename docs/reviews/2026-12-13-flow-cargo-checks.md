# Coordinating a flow’s Cargo checks

The [trial notes](2026-12-13-flow-dogfood.md#a-draft-for-this-project-not-enabled) leave long Cargo checks to the reviewer because machines announce Cargo runs and share a limited number of slots.
- Keep the trial’s long checks with the reviewer until the machine can admit flow checks alongside manual runs.
- Pilot a machine-owned Cargo launcher on blackview that both reviewers and signed flow checks call.
- Have the launcher reserve a slot before starting Cargo and enforce the machine’s target directory and job limits.
- Defer the check when the slots are full. Send start and finish notices through the machine’s existing team chat path.
- Cover success, failure, timeout and Stop. Release the slot when the Cargo process tree exits.
- Keep the owner’s signed arguments, the holder’s checkout and the check’s confinement. Keep notice credentials outside the check.
- Verify with one manual run and one flow check competing for the last slot, then repeat with Stop and a restart.
