const { startDaemon, stopDaemon, createSession } = require('./index.js');

async function test() {
  console.log('Test 1: Start daemon');
  const pid1 = await startDaemon('test-cleanup-1.cmem');
  console.log('Daemon 1 started:', pid1);
  
  await createSession('test', 'test');
  console.log('Session created');
  
  console.log('\nTest 2: Stop daemon');
  await stopDaemon(pid1);
  console.log('Daemon 1 stopped');
  
  await new Promise(resolve => setTimeout(resolve, 100));
  
  console.log('\nTest 3: Start new daemon');
  try {
    const pid2 = await startDaemon('test-cleanup-2.cmem');
    console.log('Daemon 2 started:', pid2);
    await stopDaemon(pid2);
    console.log('SUCCESS: Can start new daemon after stop');
  } catch (err) {
    console.log('ERROR:', err.message);
  }
}

test().catch(console.error);
