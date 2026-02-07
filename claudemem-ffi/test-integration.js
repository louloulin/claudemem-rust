//! Integration test for FFI with real MemStore persistence
//!
//! This test verifies that FFI calls actually persist data to .cmem files

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const { v4: uuidv4 } = require('uuid');

async function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

async function testRealPersistence() {
  console.log('🧪 Testing FFI Real Data Persistence\n');

  try {
    const addon = require('./index.js');

    // Create unique test database
    const testId = uuidv4().substring(0, 8);
    const dbPath = path.join(__dirname, `test-${testId}.cmem`);

    console.log(`📁 Test database: ${dbPath}`);

    // Cleanup before test
    if (fs.existsSync(dbPath)) {
      fs.unlinkSync(dbPath);
    }

    console.log('\n1️⃣ Starting daemon...');
    const pid = await addon.startDaemon(dbPath);
    console.log(`✅ Daemon started: PID ${pid}`);
    assert.strictEqual(typeof pid, 'number');

    // Wait for initialization
    await sleep(100);

    console.log('\n2️⃣ Checking health...');
    const health = await addon.healthCheck();
    console.log(`✅ Healthy: ${health.isHealthy}, Uptime: ${health.uptime}s`);
    assert.strictEqual(health.isHealthy, true);

    console.log('\n3️⃣ Creating session...');
    const sessionId = await addon.createSession(
      '/test/project',
      'Test prompt for real persistence'
    );
    console.log(`✅ Session created: ${sessionId}`);
    assert.ok(sessionId.startsWith('sess-'));

    console.log('\n4️⃣ Capturing observations...');
    const obs1 = await addon.captureObservation(sessionId, {
      observationType: 'user_message',
      content: 'First test message for persistence',
      metadata: [
        { key: 'test', value: 'true' },
        { key: 'seq', value: '1' }
      ]
    });
    console.log(`✅ Observation 1: ${obs1}`);
    assert.ok(obs1.startsWith('obs-'));

    const obs2 = await addon.captureObservation(sessionId, {
      observationType: 'assistant_message',
      content: 'Second test message for persistence',
      metadata: [
        { key: 'test', value: 'true' },
        { key: 'seq', value: '2' }
      ]
    });
    console.log(`✅ Observation 2: ${obs2}`);
    assert.ok(obs2.startsWith('obs-'));

    // Wait for write to flush
    await sleep(200);

    console.log('\n5️⃣ Getting observation back...');
    const retrievedObs = await addon.getObservation(obs1);
    console.log(`✅ Retrieved observation: ${JSON.stringify(retrievedObs, null, 2)}`);
    assert.ok(retrievedObs, 'Observation should exist');
    assert.strictEqual(retrievedObs.content, 'First test message for persistence');
    assert.strictEqual(retrievedObs.sessionId, sessionId);

    console.log('\n6️⃣ Getting timeline...');
    const timeline = await addon.getTimeline(sessionId);
    console.log(`✅ Timeline entries: ${timeline.length}`);
    assert.ok(Array.isArray(timeline));
    assert.ok(timeline.length >= 2, 'Should have at least 2 timeline entries');

    console.log('\n7️⃣ Searching memories...');
    const searchResults = await addon.searchMemories('persistence', 5);
    console.log(`✅ Search results: ${searchResults.length} items`);
    assert.ok(Array.isArray(searchResults));

    // If search returns real data, results should have content
    if (searchResults.length > 0) {
      console.log('   First result:', JSON.stringify(searchResults[0], null, 2));
    }

    console.log('\n8️⃣ Checking session info...');
    const session = await addon.getSession(sessionId);
    console.log(`✅ Session retrieved: ${JSON.stringify(session, null, 2)}`);
    assert.ok(session, 'Session should exist');
    assert.strictEqual(session.project, '/test/project');

    console.log('\n9️⃣ Listing sessions...');
    const sessions = await addon.listSessions(null);
    console.log(`✅ Sessions: ${sessions.length} total`);
    assert.ok(Array.isArray(sessions));
    assert.ok(sessions.length >= 1, 'Should have at least 1 session');

    console.log('\n🔟 Verifying .cmem file exists...');
    const dbExists = fs.existsSync(dbPath);
    console.log(`✅ Database file exists: ${dbExists}`);
    assert.strictEqual(dbExists, true, '.cmem file should be created');

    const dbStats = fs.statSync(dbPath);
    console.log(`   File size: ${dbStats.size} bytes`);
    assert.ok(dbStats.size > 0, 'Database should have content');

    console.log('\n1️⃣1️⃣ Stopping daemon...');
    await addon.stopDaemon(pid);
    console.log('✅ Daemon stopped');

    await sleep(100);

    console.log('\n1️⃣2️⃣ Verifying health after stop...');
    const healthAfter = await addon.healthCheck();
    console.log(`✅ Healthy: ${healthAfter.isHealthy} (should be false)`);
    assert.strictEqual(healthAfter.isHealthy, false);

    console.log('\n✅ All persistence tests passed!');
    console.log(`\n📊 Test database saved at: ${dbPath}`);
    console.log('   (You can inspect this file to verify data format)\n');

    return {
      success: true,
      dbPath,
      sessionId,
      obs1,
      obs2
    };

  } catch (err) {
    console.error('\n❌ Test failed:', err.message);
    console.error(err.stack);
    process.exit(1);
  }
}

// Run tests
testRealPersistence()
  .then(result => {
    if (result.success) {
      console.log('\n✅ Test suite completed successfully');
      process.exit(0);
    }
  })
  .catch(err => {
    console.error('\n❌ Test suite failed:', err);
    process.exit(1);
  });
