# Flows on our own board: what works today, what is missing, and a draft (t-6960)

agent-75, 2026-12-13, from the specs and the code at main (0.3.71). Nothing was enabled and no flow was run for this note: it is
read from `docs/specs/flows.md`, `docs/ux/flows.md`, ADR-0169 and the decisions list. Where it says "built", the spec says so; no real
agent was used to check it.

## What a person can do today

A flow (ADR-0169) is a small TOML graph for one project. The owner enables it in the window; it then moves the project's tasks by itself
until its limits run out or the owner stops it.

1. **Define it.** Board place, Project group, **Flow** row, **Set up a flow**: a template, a visual editor (steps as sentences, written
   back as canonical TOML), **Paste**, or **Edit as text**. The same TOML can live in the repository (`.agora/flows/<name>.toml`) for
   review and history; **a file is never run as it is**, only the bytes the owner's device signs. A changed file is a new version that
   must be enabled again.
2. **Say who does each part.** Each role slot (for example `developer`, `reviewer`) is bound to a team role or to one agent. This needs
   the team (ADR-0155) to exist: its roles are what the slots bind to.
3. **Enable it.** The owner's trusted device signs the statement (the flow's bytes, its hash, the bindings, the limits, up to 24 hours
   of life). Limits default to 10 tasks, 50 steps a task, 20 checks an hour (at most 100, 500, 120). Each machine that takes part must
   also opt in with its own policy line `flow = give | give_and_check` (default `off`; the hub cannot set it). Checks run on the machine
   that holds the task, only under `give_and_check`.
4. **Watch it.** The board's flow line (name, Running, Paused, Ended or Stopped, "3 of 10 tasks taken · 6 of 20 checks this hour"), a
   run line on each card (the step as a phrase, "went back n"), the card's Flow section (step, last note, the check's output as
   untrusted text), and the task's history (`FLOW_STEP`, on a machine's own board too).
5. **Stop it.** **Stop** on the flow line (the owner), or **Stop for this task** on a card (that task's run ends, the flow stays enabled
   and passes over the stopped card). A stop takes back gives not yet typed; a card already typed stays with its agent.

On a machine's own board the node's driver runs it about once a second; on a shared project the hub's runner does, and the machines
that agreed on `flow.shared.v1` act on its gives and checks.

## Gaps, and whether each needs a schema

| Gap | What it means for us | Schema? |
|---|---|---|
| **No `agora flow show\|stop`** (decisions.md item 39, `FlowList`) | ADR-0169 decision 7 promises `agora flow stop` on a machine; no `agora flow` command exists. The window's Stop is the only stop. A script or a terminal-only session can't stop or list a flow. | Yes: a node-local read (`FlowList`) so a CLI has something to read. Waiting on the maintainer. |
| **A flow's review task waits a second time** (Decide t-6675) | The flow makes a review task and, separately, the task goes to Review for the owner. One piece of work can ask for two accepts. | No: a decision about which one stays; the code can follow either. |
| **A reported task sent back along a back edge** (t-6674, Q7(b)) | When a check fails after a review task, the flow pauses instead of giving the task back to its developer. Today a back edge goes only to the developer **before** the review give. | No, but a decision first. |
| **A shared flow's give carries no step note** (ADR-0169 Amendment C, Proposed; t-6624 part 1) | On a shared project, the "tests failed, output below" note and the check's tail reach the next agent on a machine's own board only; a shared flow's give has no field for them. | Yes: `TaskDispatch` has no field (Amendment C proposes one). |
| **A message to the person has no inbox on a machine's own board** | `message … to = "person"` is only written to the node's log there. Use `leader` or a slot. | No. |
| **No parallel branches, timers or report fields** (Decide t-6689) | Every flow is one line of steps with back edges; "run two checks at once" or "wait until 9:00" can't be said. | Not for the first draft; a new step kind would be a schema/format step. |
| **A flow is signed for at most 24 hours** | It has to be enabled again each day. Fine for a trial, tiresome for a standing flow. | No (ADR-0169 decision 7). |
| **`include_skip_permissions` defaults to refuse** | A flow won't give to an agent that acts without asking unless the owner ticks it. Our agents mostly run that way. | No: a tick in the statement. |
| **The team must exist, with the roles bound** | A project with no team has no slots to bind. | No: it's setup. |

**Usable today with no schema:** everything in "What a person can do today", the draft below, a stop from the window, and the card's own
**Stop for this task**. The gaps that need no schema (second Review, the back edge after a review, the person's message) are
decisions, not builds.

## A draft for this project: not enabled

It follows the ADR's own example (`schema/fixtures/flows/ok-lead-dev-review.toml`) with our gates. Save it as
`.agora/flows/agora-main.toml` **only for review**; do not enable it until the person decides. Our gate on a change is wider than one
command (`AGENTS.md`: `cargo fmt`, `cargo clippy -- -D warnings`, the touched crates' tests, the web checks, `scripts/check-docs.sh`,
`scripts/check-schema.sh` for schema), and a check runs **one command, no shell**, so the draft checks the cheapest of these and leaves
the rest to the reviewer. The checks run in the checkout of the agent that holds the card.

```toml
format = 1
name = "agora-main"
slots = ["developer", "reviewer"]

[[steps]]
id = "take"
kind = "take"
column = "todo"
label = "flow"
next = "give-developer"

[[steps]]
id = "give-developer"
kind = "give"
slot = "developer"
next = "wait-developer"

[[steps]]
id = "wait-developer"
kind = "wait"
for = "reported"
seconds = 7200
next = "docs"
timeout = { to = "stuck", note = "The developer did not report in two hours." }

[[steps]]
id = "docs"
kind = "check"
argv = ["bash", "scripts/check-docs.sh"]
timeout_s = 300
next = "docs-ok"

[[steps]]
id = "docs-ok"
kind = "branch"
if_true = "fmt"
if_false = { to = "give-developer", note = "check-docs failed. Its output is below.", tail = true, max = 3 }

[[steps]]
id = "fmt"
kind = "check"
argv = ["cargo", "fmt", "--all", "--check"]
timeout_s = 300
next = "fmt-ok"

[[steps]]
id = "fmt-ok"
kind = "branch"
if_true = "give-reviewer"
if_false = { to = "give-developer", note = "cargo fmt --check failed. Its output is below.", tail = true, max = 3 }

[[steps]]
id = "give-reviewer"
kind = "give"
slot = "reviewer"
next = "wait-reviewer"

[[steps]]
id = "wait-reviewer"
kind = "wait"
for = "reported"
next = "review"

[[steps]]
id = "review"
kind = "ask"
for = "review"
next = "tell-leader"

[[steps]]
id = "tell-leader"
kind = "message"
to = "leader"
text = "A task passed its review. It still needs the full gate before the push."
next = "take"

[[steps]]
id = "stuck"
kind = "message"
to = "leader"
text = "A task is stuck with its developer."
next = "take"
```

Notes on the draft:

- **Checked with the real reader.** The draft above was read by `agora_core::flow::parse` (12 steps, no refusal) on 2026-12-13, so its keys,
  edges, `seconds`/`timeout` pairing and slots are valid. It has **not** been run by a runner, bound to a team, or signed.
- **Why the checks are small.** `cargo clippy` and the touched crates' tests take minutes and need the right export, own target and, on
  blackview and gmktec, an announced cargo run (the machine's rule). A flow's check would not announce that. The draft keeps to the
  checks that are quick and need no shared target; the reviewer slot does the rest by hand, as today.
- **Limits to set when enabling:** `tasks` 3, `checks_per_hour` 20, the 24-hour life, and no `include_skip_permissions` unless the person
  accepts that gives may reach an agent that acts without asking.
- **Bindings:** `developer` to the team's developer role, `reviewer` to a role whose agents never hold the task (the give refuses an
  author as reviewer).
- **First trial:** one small docs-only task, labelled `flow`, on a machine whose policy says `flow = give_and_check`, with the person
  watching the Flow page; stop it from the window if anything looks wrong.

## What to ask the person

1. Is the team set up with roles for `developer` and `reviewer`? If not, the first step is the team, not the flow.
2. May a flow give to agents that act without asking (`include_skip_permissions`)? Most of ours do.
3. Which machine runs the checks (`flow = give_and_check`), and may its policy line be set?
4. The three open decisions: the second Review (t-6675), a task sent back after a review (t-6674), and `agora flow show|stop` (item 39).

## First trial (2026-12-13): what it showed

The maintainer enabled the template `lead-dev-review` on 0.3.72 and moved the trial card to To do. What happened, from the hub's log:

- **The template takes any card.** Its `take` step has no label, so the flow took the oldest To do card (an old gate card whose pull request was already merged) and gave it to a developer, who released it; the flow moved it to Blocked and took the next old card. The trial's own `flow` label filter was in the draft above, not in the template. Fix: the template takes only cards with a label, and the window says so (t-6990).
- **The first gives were refused for hours with `flow.policy_off`**, although the machine's policy file already said `flow = give_and_check`. The node says its `flow` policy in the handshake and the hub trusts that until the next link; a changed policy line takes effect late. Fix: the node says a changed offer within seconds (t-6991).
- **An agent that does not read its mail does not see a give.** A give to an idle Codex terminal waits for its next turn; a Claude agent answered at once. The setup window should say which kind of agent a slot is bound to and warn for kinds that read mail only between turns (follow-up).
- **A card that is already done is still a card.** The flow gave a stale card to an agent, who released it; the flow's Blocked move was right. A take step should also skip cards whose linked work is already on main (follow-up).
- **What worked:** a give reached an agent on the machine, the agent answered, a released card went to Blocked with the flow's own history line, and the owner's Stop is one click.
