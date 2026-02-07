const { startDaemon, stopDaemon, createSession, getSession } = require('./index.js');

async function test() {
  console.log('Starting fresh daemon...');
  const pid = await startDaemon('test-debug3.cmem');
  console.log('Daemon started:', pid);
  
  console.log('\n=== Creating session ===');
  const session1 = await createSession('project-a', 'Session A');
  console.log('createSession returned:', session1);
  
  console.log('\n=== Getting session ===');
  const retrieved = await getSession(session1);
  console.log('getSession result:', retrieved ? { id: retrieved.id, project: retrieved.project } : 'null');
  console.log('IDs match?', retrieved && retrieved.id === session1);
  
  await stopDaemon(pid);
  console.log('\nDaemon stopped');
}

test().catch(console.error);
