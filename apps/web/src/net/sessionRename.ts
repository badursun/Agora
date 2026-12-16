// ADR-0190 (fork): the name of a running agent's conversation in its own tool (Claude Code's `/rename`, Codex's thread name). The
// agent's machine reads it and says it (`AgentSessionNamed`); the window may ask it to write a new one (`AgentSessionRename`), which the
// machine writes the way the tool does.
import { createContext } from 'react';
import type { AgentTileModel } from '../model';

/** The capability a machine publishes when it names conversations and renames them. */
export const SESSION_NAME_CAPABILITY = 'agent.session_name.v1';

/** The longest name, in characters (as the machine checks it). */
export const MAX_SESSION_NAME = 80;

export type SessionRenameAccess = {
  /** Whether this window may rename this agent's conversation: it runs on a machine that renames. */
  offered: (a: AgentTileModel) => boolean;
  /** Asks the agent's machine to write the name; throws the refusal's code. */
  rename: (a: AgentTileModel, name: string) => Promise<void>;
};

export const SessionRenameContext = createContext<SessionRenameAccess | undefined>(undefined);

/** A name the machine takes: trimmed, not empty, at most [`MAX_SESSION_NAME`] characters, no control character. */
export function sessionNameOk(name: string): boolean {
  // eslint-disable-next-line no-control-regex
  return name.trim() === name && name.length > 0 && [...name].length <= MAX_SESSION_NAME && !/[\u0000-\u001f\u007f-\u009f]/.test(name);
}
