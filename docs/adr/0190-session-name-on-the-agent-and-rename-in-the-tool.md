# 0190. The conversation's name on the agent, and renaming it in the tool (fork)

Status: Accepted
Accepted: 2026-12-16 (the owner: "uygundur")
Date: 2026-12-16

## Context

The owner wants to see each agent's conversation name and change it from the window, and the tool (Claude Code, Codex) should
know the new name (t-1797364488373029). Engine 40 already lists earlier conversations by the name the person gave them in the tool
(`[sessions] names`, `name_index`). The running agent's card shows Agora's agent name only, and nothing writes a name into the tool.

## Decision (proposed)

1. The node reports a running agent's conversation name when it changes: a new event `AgentSessionNamed { agent_id, name }`
   (at most 80 characters, cleaned as a title), read with the same manifest rules from the agent's bound session file. The card
   shows it under the agent's name when it differs.
2. Renaming from the window is a new command `AgentSessionRename { agent_id, name }`. The node writes the name the way the
   kind's manifest says (engine 41, `[sessions] rename`):
   - Claude Code: append one `{"type":"custom-title","customTitle":...,"sessionId":...}` line to the session file, the same
     record `/rename` writes, in one `write` with `O_APPEND`;
   - Codex: append `{"id":...,"thread_name":...,"updated_at":...}` to `session_index.jsonl` under its lock file.
   A kind without `[sessions] rename` hides the action. Nothing is typed into the terminal.
3. The name is the person's text: plain text everywhere, never an instruction, never sent to another agent.

## Consequences

Needs the owner's schema OK (one event, one command, fixtures), engine 41, and tests: a rename written as the tool writes it, the
listing and the card showing it, a kind without support, a too-long name, a file that is a link (refused, as the reader does).

## Built (2026-12-16)

As decided, with these choices: the command is `CommandRequest` 232, the event `Event` 142, the snapshot field `AgentSnapshot`
68 and the capability `agent.session_name.v1`. The node reads names every 10 s. The window shows the name on line two of the agent's
card (in place of the model) and in its tooltip, and renames it from the pencil's window ("Conversation name"); a viewer cannot.
