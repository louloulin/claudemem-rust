const { createSession, getSession, listSessions } = require('./index.js');

async function test() {
  const pid = await require('./index.js').startDaemon('test-debug2.cmem');
  
  console.log('=== Creating session ===');
  const session1 = await createSession('project-a', 'Session A');
  console.log('createSession returned:', session1);
  
  console.log('\n=== Listing sessions ===');
  const sessions = await listSessions(null, 10);
  console.log('All sessions:', sessions.map(s => ({ id: s.id, project: s.project })));
  
  console.log('\n=== Getting specific session ===');
  const retrieved = await getSession(session1);
  console.log('getSession result:', retrieved ? { id: retrieved.id, project: retrieved.project } : 'null');
  
  await require('./index.js').stopDaemon(pid);
}

test().catch(console.error);
