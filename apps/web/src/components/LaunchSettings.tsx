import { t } from '../i18n';
import { allowed, chooseSetting, settingName, type LaunchSettingChoice, type SettingsState } from './launchSettingsModel';
import { StartInfo } from './StartInfo';
import { StartPicker } from './StartPicker';
import { StartSwitch } from './StartSwitch';

/** More values than this, or a model's names, go in a list; a few (an effort) are a switch with every value in view. */
const SWITCH_MOST = 6;

// ADR-0066: the model and effort a kind takes. A setting with a list is a choice among exactly those values (a switch, or a list when they are
// many or a model); one without (a model name the tool checks itself) is a text box, with what to type in it behind the (i). Both start on "the agent's own default", which sends nothing. Render only: the choice is the parent's state.
export function LaunchSettings({ settings, chosen, onChange, disabled }: {
  settings: readonly LaunchSettingChoice[];
  chosen: SettingsState;
  onChange: (next: SettingsState) => void;
  disabled?: boolean;
}) {
  if (settings.length === 0) return null;
  return <div className="start-section grid gap-3">
    {settings.map((spec) => {
      const name = settingName(spec, t);
      const value = chosen[spec.id] ?? '';
      const own = spec.defaultValue ? t('setting-default-is', { value: spec.defaultValue }) : t('setting-default');
      const listed = spec.values.length > 0, pick = listed && (spec.id === 'model' || spec.values.length > SWITCH_MOST);
      const set = (v: string) => onChange(chooseSetting(chosen, spec, v));
      return <div key={spec.id} className="grid grid-cols-[minmax(0,1fr)] gap-1.5" data-setting={spec.id}>
        <div className="flex items-baseline gap-2">
          <h3 className="m-0 text-strong font-semibold normal-case tracking-normal text-ink">{name}</h3>
          {listed && !pick && spec.defaultValue && <span className="ms-auto text-caption text-muted">{t('agents-setting-default', { value: spec.defaultValue })}</span>}
        </div>
        {pick ? <StartPicker label={name} value={value} disabled={disabled} onChange={set}
          items={[{ value: '', label: t('setting-default'), note: spec.defaultValue || undefined }, ...spec.values.map((v) => ({ value: v, label: v }))]} />
          : listed ? <StartSwitch label={name} value={value} disabled={disabled} onChange={set} items={[{ value: '', label: t('setting-default-short'), name: own }, ...spec.values.map((v) => ({ value: v, label: v }))]} />
            : <div className="start-check"><input value={value} disabled={disabled} maxLength={128} spellCheck={false} autoCapitalize="off" autoComplete="off" className="min-w-0 flex-1 font-mono text-body" aria-label={name} placeholder={own}
              onChange={(e) => { const v = e.target.value; if (v === '' || allowed(spec, v)) set(v); }} />
              <StartInfo about={name} text={t(spec.id === 'model' ? 'setting-model-type' : 'setting-type')} /></div>}
      </div>;
    })}
  </div>;
}
