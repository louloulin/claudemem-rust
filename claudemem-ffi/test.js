//! Basic test for FFI bindings

const assert = require('assert');

async function test() {
  try {
    const addon = require('./index.js');
    
    console.log('Testing lifecycle functions...');

    // Test health check (should be unhealthy initially)
    const health = await addon.healthCheck();
    console.log('Health check:', health);
    assert.strictEqual(health.isHealthy, false);

    // Test start daemon
    const pid = await addon.startDaemon('/path/to/config.cmem');
    console.log('Started daemon with PID:', pid);
    assert.strictEqual(typeof pid, 'number');

    // Test health check again (should be healthy now)
    const health2 = await addon.healthCheck();
    console.log('Health check after start:', health2);
    assert.strictEqual(health2.isHealthy, true);

    console.log('Testing session functions...');

    // Test create session
    const sessionId = await addon.createSession(
      '/path/to/project',
      'Help me build a feature'
    );
    console.log('Created session:', sessionId);
    assert.strictEqual(typeof sessionId, 'string');
    assert(sessionId.startsWith('sess-'));

    console.log('Testing observation functions...');

    // Test capture observation
    const obsId = await addon.captureObservation(sessionId, {
      observationType: 'tool_use',
      content: 'Executed cargo build',
      metadata: [
        { key: 'exit_code', value: '0' },
        { key: 'duration_ms', value: '1234' }
      ]
    });
    console.log('Captured observation:', obsId);
    assert.strictEqual(typeof obsId, 'string');

    console.log('Testing search functions...');

    // Test search
    const results = await addon.searchMemories('cargo build', 10);
    console.log('Search results:', results);
    assert(Array.isArray(results));

    // Test timeline
    const timeline = await addon.getTimeline(sessionId);
    console.log('Timeline entries:', timeline);
    assert(Array.isArray(timeline));

    console.log('Testing stop daemon...');

    // Test stop daemon
    await addon.stopDaemon(pid);
    console.log('Stopped daemon');

    // Test health check (should be unhealthy again)
    const health3 = await addon.healthCheck();
    console.log('Health check after stop:', health3);
    assert.strictEqual(health3.isHealthy, false);
    
    console.log('\n✅ All tests passed!');
  } catch (err) {
    console.error('❌ Test failed:', err);
    process.exit(1);
  }
}

test();
