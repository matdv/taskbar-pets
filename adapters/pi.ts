import { randomUUID } from 'node:crypto';
import { signal } from './signal.mjs';

export default function pip(pi) {
  const id = randomUUID();
  let active = false;
  const start = () => { active = true; signal('pi', id, 'busy'); };
  const finish = () => { active = false; signal('pi', id, 'idle'); };
  pi.on('agent_start', start);
  pi.on('turn_start', () => { if (active) start(); });
  pi.on('agent_settled', finish);
  pi.on('session_shutdown', finish);
}
