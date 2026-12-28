import { homedir } from 'node:os';
import { join } from 'node:path';
import { randomUUID } from 'node:crypto';
import { chmodSync, lstatSync, mkdirSync, renameSync, unlinkSync, writeFileSync } from 'node:fs';

export function signal(tool, id, state) {
  if (!['pi', 'claude'].includes(tool) || typeof id !== 'string' || !/^[a-zA-Z0-9_-]{1,54}$/.test(id)) return;
  const home = homedir();
  const base = process.platform === 'win32' ? process.env.APPDATA :
    process.platform === 'darwin' ? join(home, 'Library', 'Application Support') :
    process.env.XDG_CONFIG_HOME || join(home, '.config');
  let temp;
  try {
    const dir = join(base, 'pip-penguin', 'signals');
    mkdirSync(dir, {recursive:true, mode:0o700});
    if (!lstatSync(dir).isDirectory()) return;
    if (process.platform !== 'win32') chmodSync(dir, 0o700);
    temp = join(dir, '.' + randomUUID());
    writeFileSync(temp, state, {mode:0o600, flag:'wx'});
    renameSync(temp, join(dir, tool + '-' + id));
  } catch {
    // Desktop notifications must never stop an agent.
    if (temp) { try { unlinkSync(temp); } catch {} }
  }
}
