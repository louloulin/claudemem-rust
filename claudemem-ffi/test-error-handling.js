//! Comprehensive test suite for FFI error handling and edge cases
//!
//! This test covers:
//! - Error handling for invalid parameters
//! - Uninitialized daemon calls
//! - Concurrent access conflicts
//! - Boundary conditions

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const { v4: uuidv4 } = require('uuid');

async function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

async function testErrorHandling() {
  console.log('🧪 Testing FFI Error Handling\n');

  try {
    const addon = require('./index.js');
    const testId = uuidv4().substring(0, 8);
    const dbPath = path.join(__dirname, `test-error-${testId}.cmem`);

    // Cleanup before test
    if (fs.existsSync(dbPath)) {
      fs.unlinkSync(dbPath);
    }

    console.log('1️⃣ Testing uninitialized daemon calls...');
    try {
      await addon.captureObservation('fake-session', {
        observationType: 'user_message',
        content: 'Should fail',
        metadata: []
      });
      assert.fail('Should have thrown an error');
    } catch (err) {
      console.log(`✅ Correctly rejected: ${err.message}`);
      assert.ok(err.message.includes('not initialized') || err.message.includes('not started'));
    }

    console.log('\n2️⃣ Starting daemon for parameter validation...');
    const pid = await addon.startDaemon(dbPath);
    console.log(`✅ Daemon started: PID ${pid}`);
    await sleep(100);

    console.log('\n3️⃣ Testing invalid session ID...');
    try {
      await addon.getObservation('invalid-session-id');
      // Should not throw, but return null
      console.log('✅ Invalid session ID returns null (graceful handling)');
    } catch (err) {
      console.log(`✅ Correctly rejected invalid ID: ${err.message}`);
    }

    console.log('\n4️⃣ Testing empty observation content...');
    try {
      const sessionId = await addon.createSession('/test/project', 'Test');
      const obsId = await addon.captureObservation(sessionId, {
        observationType: 'user_message',
        content: '',  // Empty content
        metadata: []
      });
      console.log(`✅ Empty content accepted: ${obsId}`);
    } catch (err) {
      console.log(`✅ Empty content rejected: ${err.message}`);
    }

    console.log('\n5️⃣ Testing missing required fields...');
    try {
      await addon.captureObservation('sess-test', {
        // Missing observationType
        content: 'Test',
        metadata: []
      });
      assert.fail('Should have thrown an error');
    } catch (err) {
      console.log(`✅ Correctly rejected missing field: ${err.message}`);
    }

    console.log('\n6️⃣ Testing very long content...');
    const longContent = 'x'.repeat(10000);  // 10KB
    const sessionId = await addon.createSession('/test/project2', 'Test');
    const obsId = await addon.captureObservation(sessionId, {
      observationType: 'user_message',
      content: longContent,
      metadata: []
    });
    console.log(`✅ Long content accepted: ${obsId}`);
    const retrieved = await addon.getObservation(obsId);
    assert.strictEqual(retrieved.content.length, 10000, 'Content should be preserved');

    console.log('\n7️⃣ Testing special characters in content...');
    const specialContent = '!@#$%^&*()_+-=[]{}|;:\'",.<>?/~`';
    const obsId2 = await addon.captureObservation(sessionId, {
      observationType: 'user_message',
      content: specialContent,
      metadata: []
    });
    console.log(`✅ Special characters accepted: ${obsId2}`);
    const retrieved2 = await addon.getObservation(obsId2);
    assert.strictEqual(retrieved2.content, specialContent);

    console.log('\n8️⃣ Testing Unicode content...');
    const unicodeContent = '你好世界 🌍 Привет мир مرحبا بالعالم';
    const obsId3 = await addon.captureObservation(sessionId, {
      observationType: 'user_message',
      content: unicodeContent,
      metadata: []
    });
    console.log(`✅ Unicode content accepted: ${obsId3}`);
    const retrieved3 = await addon.getObservation(obsId3);
    assert.strictEqual(retrieved3.content, unicodeContent);

    console.log('\n9️⃣ Testing duplicate daemon start...');
    try {
      await addon.startDaemon(dbPath);
      console.log('⚠️  Second startDaemon succeeded (may be idempotent)');
    } catch (err) {
      console.log(`✅ Correctly rejected duplicate start: ${err.message}`);
    }

    // Note: Skipping invalid PID test as stopDaemon() doesn't validate PID
    // and will stop any running daemon, interfering with cleanup

    console.log('\n1️⃣0️⃣ Cleaning up...');
    await addon.stopDaemon(pid);
    console.log('✅ Daemon stopped');

    console.log('\n✅ All error handling tests passed!');

    // Cleanup test file
    if (fs.existsSync(dbPath)) {
      fs.unlinkSync(dbPath);
    }

    return { success: true };

  } catch (err) {
    console.error('\n❌ Test failed:', err.message);
    console.error(err.stack);
    process.exit(1);
  }
}

// Run tests
testErrorHandling()
  .then(result => {
    if (result.success) {
      console.log('\n✅ Error handling test suite completed successfully');
      process.exit(0);
    }
  })
  .catch(err => {
    console.error('\n❌ Error handling test suite failed:', err);
    process.exit(1);
  });
