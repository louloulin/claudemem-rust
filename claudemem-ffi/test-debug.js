const { createSession, getSession } = require('./index.js');

async function test() {
  const pid = await require('./index.js').startDaemon('test-debug.cmem');
  
  const session1 = await createSession('project-a', 'Session A');
  console.log('Created session:', session1);
  
  const retrieved = await getSession(session1);
  console.log('Retrieved session:', JSON.stringify(retrieved, null, 2));
  console.log('IDs match?', retrieved.id === session1);
  
  await require('./index.js').stopDaemon(pid);
}

test().catch(console.error);
