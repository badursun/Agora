import { shellInvoke } from './desktopShell';

/** The desktop can open its own window for this machine. That window chooses and saves the permission. */
export async function desktopFlow(machine: string, open: boolean): Promise<boolean> {
  const invoke = shellInvoke(typeof window === 'undefined' ? undefined : window);
  if (!invoke) return false;
  try {
    return await invoke('open_flow_settings', { machine, open }) === true;
  } catch {
    return false;
  }
}
