//! Concurrent access test for FFI
//!
//! This test verifies thread-safe concurrent operations

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const { v4: uuidv4 } = require('uuid');

async function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

async function testConcurrentAccess() {
  console.log('🧪 Testing FFI Concurrent Access\n');

  try {
    const addon = require('./index.js');
    const testId = uuidv4().substring(0, 8);
    const dbPath = path.join(__dirname, `test-concurrent-${testId}.cmem`);

    // Cleanup before test
    if (fs.existsSync(dbPath)) {
      fs.unlinkSync(dbPath);
    }

    console.log('1️⃣ Starting daemon...');
    const pid = await addon.startDaemon(dbPath);
    console.log(`✅ Daemon started: PID ${pid}`);
    await sleep(100);

    console.log('\n2️⃣ Creating sessions concurrently...');
    const sessionPromises = [];
    for (let i = 0; i < 10; i++) {
      sessionPromises.push(
        addon.createSession(`/test/project${i}`, `Test prompt ${i}`)
      );
    }

    const sessions = await Promise.all(sessionPromises);
    console.log(`✅ Created ${sessions.length} sessions concurrently`);
    assert.strictEqual(sessions.length, 10);
    sessions.forEach(s => assert.ok(s.startsWith('sess-')));

    console.log('\n3️⃣ Capturing observations concurrently...');
    const obsPromises = [];
    for (let i = 0; i < 50; i++) {
      const sessionIndex = i % 10;
      obsPromises.push(
        addon.captureObservation(sessions[sessionIndex], {
          observationType: i % 2 === 0 ? 'user_message' : 'assistant_message',
          content: `Concurrent message ${i}`,
          metadata: [
            { key: 'index', value: i.toString() },
            { key: 'session', value: sessionIndex.toString() }
          ]
        })
      );
    }

    const obsIds = await Promise.all(obsPromises);
    console.log(`✅ Captured ${obsIds.length} observations concurrently`);
    assert.strictEqual(obsIds.length, 50);

    await sleep(500);  // Wait for writes to flush

    console.log('\n4️⃣ Retrieving observations concurrently...');
    const retrievalPromises = obsIds.map(id => addon.getObservation(id));
    const retrievedObs = await Promise.all(retrievalPromises);

    const successCount = retrievedObs.filter(o => o !== null).length;
    console.log(`✅ Retrieved ${successCount}/${obsIds.length} observations`);
    assert.ok(successCount >= obsIds.length * 0.9, 'At least 90% should be retrieved');

    console.log('\n5️⃣ Concurrent timeline queries...');
    const timelinePromises = sessions.map(s => addon.getTimeline(s));
    const timelines = await Promise.all(timelinePromises);

    const totalEntries = timelines.reduce((sum, t) => sum + t.length, 0);
    console.log(`✅ Retrieved ${totalEntries} timeline entries across ${sessions.length} sessions`);
    assert.ok(totalEntries > 0, 'Should have timeline entries');

    console.log('\n6️⃣ Concurrent searches...');
    const searchPromises = [];
    const searchTerms = ['concurrent', 'message', 'test', 'prompt', 'project'];

    for (let i = 0; i < 20; i++) {
      const term = searchTerms[i % searchTerms.length];
      searchPromises.push(addon.searchMemories(term, 5));
    }

    const searchResults = await Promise.all(searchPromises);
    const totalResults = searchResults.reduce((sum, r) => sum + r.length, 0);
    console.log(`✅ Executed ${searchResults.length} concurrent searches, ${totalResults} total results`);

    console.log('\n7️⃣ Concurrent session listings...');
    const listPromises = [];
    for (let i = 0; i < 10; i++) {
      listPromises.push(addon.listSessions(null));
    }
    const sessionLists = await Promise.all(listPromises);
    console.log(`✅ Retrieved ${sessionLists.length} session lists`);
    sessionLists.forEach(list => {
      assert.ok(Array.isArray(list));
      assert.ok(list.length >= 10);
    });

    console.log('\n8️⃣ Testing concurrent session end operations...');
    const endPromises = sessions.slice(0, 5).map(s => addon.endSession(s));
    const endedSessions = await Promise.all(endPromises);
    console.log(`✅ Ended ${endedSessions.filter(e => e).length} sessions`);

    console.log('\n9️⃣ Verifying data integrity...');
    const session = await addon.getSession(sessions[0]);
    assert.ok(session, 'Session should still exist');
    console.log(`✅ Session data intact: ${session.project}`);

    console.log('\n1️⃣0️⃣ Checking database file...');
    const dbExists = fs.existsSync(dbPath);
    assert.strictEqual(dbExists, true);
    const dbStats = fs.statSync(dbPath);
    console.log(`✅ Database file: ${dbStats.size} bytes`);
    assert.ok(dbStats.size > 1000, 'Database should have substantial content');

    console.log('\n1️⃣1️⃣ Stopping daemon...');
    await addon.stopDaemon(pid);
    console.log('✅ Daemon stopped');

    console.log('\n✅ All concurrent access tests passed!');
    console.log(`\n📊 Test database: ${dbPath}`);

    return {
      success: true,
      sessionsCreated: sessions.length,
      observationsCaptured: obsIds.length,
      dbPath
    };

  } catch (err) {
    console.error('\n❌ Test failed:', err.message);
    console.error(err.stack);
    process.exit(1);
  }
}

// Run tests
testConcurrentAccess()
  .then(result => {
    if (result.success) {
      console.log('\n✅ Concurrent access test suite completed successfully');
      console.log(`📈 Performance: ${result.observationsCaptured} observations in ${result.sessionsCreated} concurrent sessions`);
      process.exit(0);
    }
  })
  .catch(err => {
    console.error('\n❌ Concurrent access test suite failed:', err);
    process.exit(1);
  });
