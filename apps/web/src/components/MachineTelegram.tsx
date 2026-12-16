import { useEffect, useState } from 'react';
import { getLanguage, t } from '../i18n';
import type { MachineModel } from '../net/view';
import { Button } from './kit';

// ADR-0193 (fork): a machine's own Telegram bot for its leaders' questions, on the machine's page. The token is write only: the machine
// says whether one is set and its last four characters, never the token.

export const TELEGRAM_CAPABILITY = 'node.telegram.v1';

/** `TelegramState`. */
export const TelegramStates = { off: 1, notSet: 2, working: 3, refused: 4, unreachable: 5 } as const;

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

/** A bot token's shape, as the machine checks it. */
export function tokenShape(token: string): boolean {
  return /^\d{1,20}:[A-Za-z0-9_-]{30,100}$/.test(token);
}

function stateKey(v: TelegramView): string {
  switch (v.state) {
    case TelegramStates.working: return 'telegram-state-working';
    case TelegramStates.refused: return 'telegram-state-refused';
    case TelegramStates.unreachable: return 'telegram-state-unreachable';
    case TelegramStates.notSet: return 'telegram-state-not-set';
    default: return 'telegram-state-off';
  }
}

export function MachineTelegram({ machine, actions }: { machine: MachineModel; actions: TelegramActions }) {
  const [view, setView] = useState<TelegramView>();
  const [failed, setFailed] = useState(false);
  const [enabled, setEnabled] = useState(false);
  const [token, setToken] = useState('');
  const [user, setUser] = useState('');
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState(false);

  const take = (v: TelegramView) => { setView(v); setEnabled(v.enabled); setUser(v.ownerUserId === '0' ? '' : v.ownerUserId); setToken(''); setFailed(false); };
  useEffect(() => { let on = true; actions.load(machine.id).then((v) => { if (on) take(v); }, () => { if (on) setFailed(true); }); return () => { on = false; }; }, [machine.id, actions]);

  const userOk = /^\d{1,15}$/.test(user) && user !== '0';
  const tokenOk = token === '' ? !!view?.tokenSet || !enabled : tokenShape(token.trim());
  const ready = !busy && (!enabled || userOk) && tokenOk;
  const run = async (f: () => Promise<TelegramView>) => {
    setBusy(true); setSaved(false);
    try { take(await f()); setSaved(true); } catch { setFailed(true); } finally { setBusy(false); }
  };

  if (!view) return failed ? <p role="alert" className="m-0 text-sm text-danger">{t('telegram-load-failed')}</p> : <p className="muted m-0 text-sm">{t('telegram-loading')}</p>;
  const st = stateKey(view);
  return <div className="grid gap-3" data-telegram>
    <p className="muted m-0 text-sm">{t('telegram-explain')}</p>
    <label className="flex items-center gap-2 text-sm"><input type="checkbox" checked={enabled} onChange={(e) => setEnabled(e.target.checked)} />{t('telegram-enabled')}</label>
    <label className="grid gap-1 text-sm">
      <span>{t('telegram-token')}</span>
      <input className="kit-input" type="password" autoComplete="off" spellCheck={false} dir="ltr" value={token} onChange={(e) => setToken(e.target.value)}
        placeholder={view.tokenSet ? t('telegram-token-kept', { short: view.tokenHint }) : t('telegram-token-placeholder')} aria-invalid={token !== '' && !tokenShape(token.trim())} />
      <span className="muted text-xs">{t('telegram-token-help')}</span>
    </label>
    <label className="grid gap-1 text-sm">
      <span>{t('telegram-user')}</span>
      <input className="kit-input" inputMode="numeric" dir="ltr" value={user} onChange={(e) => setUser(e.target.value.trim())} placeholder="123456789" aria-invalid={user !== '' && !userOk} />
      <span className="muted text-xs">{t('telegram-user-help')}</span>
    </label>
    <p className={`m-0 text-sm ${view.state === TelegramStates.refused || view.state === TelegramStates.unreachable ? 'text-danger' : 'muted'}`} role="status">
      {t(st)}{saved && ` · ${t('telegram-saved')}`}
    </p>
    {failed && <p role="alert" className="m-0 text-sm text-danger">{t('telegram-save-failed')}</p>}
    <div className="flex flex-wrap gap-2">
      <Button variant="primary" disabled={!ready} onClick={() => run(() => actions.save(machine.id, { enabled, botToken: token.trim(), ownerUserId: userOk ? user : '0', language: getLanguage() === 'tr' ? 'tr' : 'en' }))}>{t('telegram-save')}</Button>
      <Button disabled={busy || !view.enabled || !view.tokenSet || view.ownerUserId === '0'} onClick={() => run(() => actions.test(machine.id))}>{t('telegram-test')}</Button>
    </div>
  </div>;
}
