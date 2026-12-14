import { useId, useState } from 'react';
import { Icon } from '../components/Icon';
import { MachineFlowPermission } from '../components/MachineFlow';
import { Button } from '../components/kit';
import { t } from '../i18n';
import { visible } from '../net/hidden';
import type { FlowMachine, MachineFlowChoice } from './flowSource';

export const FLOW_MACHINE_CHOICE_KEY: Record<MachineFlowChoice, string> = {
  give_and_check: 'flow-machine-give-and-check',
  give: 'flow-machine-give',
  off: 'flow-machine-off',
};

export function FlowSetupMachines({ machines, owner }: { machines: readonly FlowMachine[]; owner: boolean }) {
  const [selected, setSelected] = useState<string>();
  const panelId = useId();
  return <ul className="m-0 grid list-none p-0">
    {machines.map((machine) => {
      const expanded = owner && selected === machine.id;
      return <li key={machine.id} className="flow-row" data-flow-machine={machine.choice}>
        <Icon name={machine.choice === 'off' ? 'shieldOff' : 'machine'} className="size-4 text-muted" />
        <span className="grid min-w-0">
          <span className="truncate">{visible(machine.name)}</span>
          <span className="text-caption text-muted">{t(machine.online === false ? 'machine-flow-unavailable' : FLOW_MACHINE_CHOICE_KEY[machine.choice])}</span>
        </span>
        {owner && <Button size="sm" aria-expanded={expanded} aria-controls={expanded ? panelId : undefined}
          aria-label={t('machine-manage-name', { name: visible(machine.name) })}
          onClick={() => setSelected(expanded ? undefined : machine.id)}>{t('shell-machine-manage')}</Button>}
        {expanded && <div id={panelId} className="col-span-full min-w-0"><MachineFlowPermission machine={machine} owner /></div>}
      </li>;
    })}
  </ul>;
}
