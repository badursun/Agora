import type { MachineModel } from './view';

// Fork (t-1797507405541017): what the window needs of a machine's Telegram and Reminders tabs before it opens them: their capabilities,
// shapes and whether a machine offers them. The tabs themselves load when they are opened.

export const TELEGRAM_CAPABILITY = 'node.telegram.v1';
export interface TelegramView {
  enabled: boolean;
  tokenSet: boolean;
  tokenHint: string;
  ownerUserId: string;
  state: number;
  language: string;
}

export interface TelegramChange { enabled: boolean; botToken: string; ownerUserId: string; language: string }

/** What reads and changes a machine's bridge (signed by this device; the machine answers its owner only). */
export interface TelegramActions {
  load: (node: string) => Promise<TelegramView>;
  save: (node: string, change: TelegramChange) => Promise<TelegramView>;
  test: (node: string) => Promise<TelegramView>;
}

export function canTelegram(m: MachineModel): boolean {
  return !!m.online && !!m.capabilities?.includes(TELEGRAM_CAPABILITY);
}

export const REMINDERS_CAPABILITY = 'node.mesh_reminders.v1';

/** ADR-0194 (fork): the machine keeps its board's desk, and takes the claim limit and approval with the reminders. */
export const TASK_DESK_CAPABILITY = 'node.task_desk.v1';

export interface Reminders { idleMinutes: number; leaderMinutes: number; claimLimit?: number; approval?: boolean }

export interface ReminderActions {
  load: (node: string) => Promise<Reminders>;
  save: (node: string, r: Reminders) => Promise<Reminders>;
}

export function canSetReminders(m: MachineModel): boolean {
  return !!m.online && !!m.capabilities?.includes(REMINDERS_CAPABILITY);
}

