# Review cards: evidence lines (2026-12-13)

One file that collects the one-line answers to the review cards' evidence gaps. Each line names the card, what was checked, and the result
(fixed, measured and kept, deferred, or answered by the spec). Others append their lines under their own heading.

## agent-42

- **t-6653** (a card's Stop for one task ends that task's run only): the card's commit `5e62b3b8` does not exist in the repository (`git cat-file`
  says it is not a valid object); the change is `6f047e351` on main, "fix(flows): a card's Stop for one task ends that task's run only (t-6653)".
  Read the review against that commit.

## agent-227

- **t-6781** (the window stops saying a URL server with a secret "is not given yet", ADR-0133): the fix is `9ffd8ffe7`. Web gate on a tree that has it: `tsc`
  and `tsc -p plugins` clean and the full vitest, 587 files and 5,101 tests, all ok. The Settings "Shared with agents" block is in the Docker visual
  regression's Settings screens, re-baselined with the fix in `5ec2b6164` and run again on that exact tree (22 screens ok; only the four Settings screens
  differed, by 0.03%, from the shortened Helper line): `apps/web/visual/settings-desktop-dark.png`, `settings-desktop-light.png`, `settings-phone-dark.png` and
  `settings-phone-light.png`. In `settings-desktop-dark.png` the URL server `issues` (`https://mcp.example.com/issues`) reads "No machine refused it", and
  no server says it "is not given yet"; the machines' refusals shown (`docs-search`, `pg-schema`) are the refused-on-N-machines lines. No new shots were taken.
