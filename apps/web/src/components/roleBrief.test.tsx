import { renderToStaticMarkup } from 'react-dom/server';
import { expect, it } from 'vitest';
import { TEAM_ROLES } from '../net/team';
import { rolePreset } from '../net/teamStart';
import { INSTRUCTION_MAX } from '../readyAgent/presets';
import { RoleBrief, withBrief } from './RoleBrief';

it.each(TEAM_ROLES)('offers a specialization and keeps the %s assignment separate', role => {
  expect(renderToStaticMarkup(<RoleBrief role={role} value="" change={() => {}} />)).toContain('aria-pressed');
  expect(withBrief(role, '')).toEqual(rolePreset(role));
  const edited = withBrief(role, 'Plan\u202e\n' + 'x'.repeat(3000));
  expect(edited?.role).toBe(role);
  expect(edited?.instruction).toContain(rolePreset(role)?.instruction + '\n\nPlan\n');
  expect(edited?.instruction.length).toBe(INSTRUCTION_MAX);
});
