import { useState } from 'react';
import { t } from '../i18n';
import { copyOrSay } from '../net/copyRefused';
import { machineFlowChoice } from '../net/flowLive';
import type { MachineModel } from '../net/view';
import type { MachineFlowChoice } from '../flows/flowSource';
import { Icon } from './Icon';
import { Button, Pill } from './kit';

const modeLabel: Record<MachineFlowChoice, string> = {
  off: 'machine-flow-off',
  give: 'machine-flow-give',
  give_and_check: 'machine-flow-check',
};
const modes: MachineFlowChoice[] = ['off', 'give', 'give_and_check'];

export function MachineFlow({ machine, owner, live }: { machine: MachineModel; owner: boolean; live: boolean }) {
  const [copied, setCopied] = useState<MachineFlowChoice>();
  const current = machineFlowChoice(machine.capabilities);
  const known = machine.online && live;
  const path = machine.os === 'windows' ? '%USERPROFILE%\\.agora\\data\\policy' : '~/.agora/data/policy';
  return <section className="kit-card grid min-w-0 content-start gap-3" aria-label={t('machine-flow-title')}>
    <div className="flex flex-wrap items-center justify-between gap-2">
      <h3 className="machine-section-title"><Icon name="flow" className="size-4 text-muted" />{t('machine-flow-title')}</h3>
      <Pill tone={known && current !== 'off' ? 'finished' : 'plain'}>{t(known ? modeLabel[current] : 'machine-flow-unavailable')}</Pill>
    </div>
    {owner && <>
      <p className="m-0 text-xs text-muted">{t('machine-flow-edit')}</p>
      <code className="machines-cmd break-all" dir="ltr">{path}</code>
      <p className="m-0 text-xs text-muted">{t('machine-flow-custom-path')}</p>
      <ul className="m-0 grid list-none gap-1 p-0">
        {modes.map((value) => {
          const line = `flow = ${value}`;
          return <li key={value} className="flex min-w-0 flex-wrap items-center justify-between gap-2 border-t border-line pt-2">
            <span className="grid gap-1 text-xs"><b>{t(modeLabel[value])}</b><code dir="ltr" className="text-muted">{line}</code></span>
            <Button size="sm" variant="ghost" aria-label={t('machine-flow-copy', { value: line })} onClick={async () => {
              setCopied(await copyOrSay(line) ? value : undefined);
            }}><Icon name="copy" className="size-3.5" />{t(copied === value ? 'machine-flow-copied' : 'machine-flow-copy-button')}</Button>
          </li>;
        })}
      </ul>
      <p className="sr-only" aria-live="polite">{copied && t('machine-flow-copied-line', { value: `flow = ${copied}` })}</p>
      <p className="m-0 text-xs text-muted">{t('machine-flow-reconnect')}</p>
    </>}
  </section>;
}
