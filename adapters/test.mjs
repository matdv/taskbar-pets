import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import pip from './pi.ts';

test('Claude hooks and Pi lifecycles stay independent', () => {
  const root = mkdtempSync(join(tmpdir(),'pip-test-'));
  Object.assign(process.env,{HOME:root, XDG_CONFIG_HOME:root, APPDATA:root});
  const dir = join(root, process.platform==='darwin'?'Library/Application Support':'', 'pip-penguin','signals');
  const read = id => readFileSync(join(dir,id),'utf8');
  try {
    const events = {};
    pip({on:(e,fn)=>{events[e]=fn;}});
    events.agent_start();
    const [key] = readdirSync(dir);
    assert.equal(read(key),'busy');
    for (const [hook_event_name, state] of Object.entries({UserPromptSubmit:'busy',PermissionRequest:'wait',PostToolUse:'busy',StopFailure:'error',Interrupt:'idle',Stop:'idle'})) {
      const result = spawnSync(process.execPath,[fileURLToPath(new URL('./claude.mjs',import.meta.url)),'--pip-hook'],
        {input:JSON.stringify({session_id:'demo',hook_event_name,prompt:'never logged'})});
      assert.equal(result.status,0);
      assert.equal(read('claude-demo'),state);
      assert.equal(read(key),'busy');
    }
    events.agent_settled();
    assert.equal(read(key),'idle');
    events.agent_start();
    events.session_shutdown();
    assert.equal(read(key),'idle');
  } finally { rmSync(root,{recursive:true,force:true}); }
});
