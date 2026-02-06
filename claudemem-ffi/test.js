//! Basic test for FFI bindings

const assert = require('assert');

async function test() {
  try {
    const addon = require('./index.js');
    
    console.log('Testing lifecycle functions...');
    
    // Test health check (should be unhealthy initially)
    const health = await addon.health_check();
    console.log('Health check:', health);
    assert.strictEqual(health.is_healthy, false);
    
    // Test start daemon
    const pid = await addon.start_daemon('/path/to/config.cmem');
    console.log('Started daemon with PID:', pid);
    assert.strictEqual(typeof pid, 'number');
    
    // Test health check again (should be healthy now)
    const health2 = await addon.health_check();
    console.log('Health check after start:', health2);
    assert.strictEqual(health2.is_healthy, true);
    
    console.log('Testing session functions...');
    
    // Test create session
    const sessionId = await addon.create_session(
      '/path/to/project',
      'Help me build a feature'
    );
    console.log('Created session:', sessionId);
    assert.strictEqual(typeof sessionId, 'string');
    assert(sessionId.startsWith('sess-'));
    
    console.log('Testing observation functions...');
    
    // Test capture observation
    const obsId = await addon.capture_observation(sessionId, {
      observation_type: 'tool_use',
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
    const results = await addon.search_memories('cargo build', 10);
    console.log('Search results:', results);
    assert(Array.isArray(results));
    
    // Test timeline
    const timeline = await addon.get_timeline(sessionId);
    console.log('Timeline entries:', timeline);
    assert(Array.isArray(timeline));
    
    console.log('Testing stop daemon...');
    
    // Test stop daemon
    await addon.stop_daemon(pid);
    console.log('Stopped daemon');
    
    // Test health check (should be unhealthy again)
    const health3 = await addon.health_check();
    console.log('Health check after stop:', health3);
    assert.strictEqual(health3.is_healthy, false);
    
    console.log('\n✅ All tests passed!');
  } catch (err) {
    console.error('❌ Test failed:', err);
    process.exit(1);
  }
}

test();
