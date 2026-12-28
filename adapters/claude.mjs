import { signal } from './signal.mjs';
import { readFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const states = {
  UserPromptSubmit:'busy', PreToolUse:'busy', PermissionRequest:'wait',
  PostToolUse:'busy', PostToolUseFailure:'busy', Stop:'idle',
  StopFailure:'error', Interrupt:'idle', SessionEnd:'idle'
};
if (process.argv[2] === '--pip-hook') {
  try {
    const {session_id, hook_event_name, tool_name} = JSON.parse(readFileSync(0,'utf8'));
    if (Object.hasOwn(states, hook_event_name)) signal('claude', session_id, hook_event_name === 'PreToolUse' && tool_name === 'AskUserQuestion' ? 'wait' : states[hook_event_name]);
  } catch { /* Ignore incomplete hook input. */ }
} else {
  // Limit hooks to the launched session. Never rewrite global Claude settings.
  const quote = path => "'" + path.replaceAll('\\','/').replaceAll("'", "'\\''") + "'";
  const command = quote(process.execPath) + ' ' + quote(fileURLToPath(import.meta.url)) + ' --pip-hook';
  const hooks = Object.fromEntries(Object.keys(states).map(event =>
    [event, [{hooks:[{type:'command',command,timeout:3}]}]]));
  const result = spawnSync('claude',['--settings', JSON.stringify({hooks}), ...process.argv.slice(2)],{stdio:'inherit'});
  if(result.error) console.error(result.error.message);
  process.exitCode = result.status ?? 1;
}
