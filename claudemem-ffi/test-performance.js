//! Performance and stress test for FFI
//!
//! This test measures:
//! - Operation latencies
//! - Memory usage
//! - Throughput under load
//! - Large dataset handling

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const { v4: uuidv4 } = require('uuid');

async function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

function formatMemoryUsage() {
  const usage = process.memoryUsage();
  return {
    rss: `${Math.round(usage.rss / 1024 / 1024)}MB`,
    heapTotal: `${Math.round(usage.heapTotal / 1024 / 1024)}MB`,
    heapUsed: `${Math.round(usage.heapUsed / 1024 / 1024)}MB`,
    external: `${Math.round(usage.external / 1024 / 1024)}MB`
  };
}

async function testPerformance() {
  console.log('🧪 Testing FFI Performance\n');

  try {
    const addon = require('./index.js');
    const testId = uuidv4().substring(0, 8);
    const dbPath = path.join(__dirname, `test-perf-${testId}.cmem`);

    // Cleanup before test
    if (fs.existsSync(dbPath)) {
      fs.unlinkSync(dbPath);
    }

    console.log('📊 Initial memory usage:', formatMemoryUsage());

    console.log('\n1️⃣ Measuring daemon startup time...');
    const startTime = Date.now();
    const pid = await addon.startDaemon(dbPath);
    const startupTime = Date.now() - startTime;
    console.log(`✅ Daemon started: PID ${pid} (${startupTime}ms)`);
    assert.ok(startupTime < 5000, 'Startup should be under 5 seconds');
    await sleep(100);

    console.log('\n2️⃣ Measuring session creation latency...');
    const sessionTimes = [];
    const sessions = [];

    for (let i = 0; i < 100; i++) {
      const s = Date.now();
      const sessionId = await addon.createSession(`/test/project${i}`, `Test prompt ${i}`);
      const e = Date.now();
      sessionTimes.push(e - s);
      sessions.push(sessionId);
    }

    const avgSessionTime = sessionTimes.reduce((a, b) => a + b, 0) / sessionTimes.length;
    const maxSessionTime = Math.max(...sessionTimes);
    const minSessionTime = Math.min(...sessionTimes);
    console.log(`✅ Created 100 sessions`);
    console.log(`   Average: ${avgSessionTime.toFixed(2)}ms`);
    console.log(`   Min: ${minSessionTime}ms, Max: ${maxSessionTime}ms`);
    assert.ok(avgSessionTime < 100, 'Average session creation should be under 100ms');

    console.log('\n3️⃣ Measuring observation capture throughput...');
    const obsCount = 1000;
    const captureStart = Date.now();
    const capturedObsIds = [];

    for (let i = 0; i < obsCount; i++) {
      const sessionIndex = i % 100;
      const obsId = await addon.captureObservation(sessions[sessionIndex], {
        observationType: i % 2 === 0 ? 'user_message' : 'assistant_message',
        content: `Performance test message ${i} with some content to make it realistic`,
        metadata: [
          { key: 'index', value: i.toString() },
          { key: 'timestamp', value: Date.now().toString() }
        ]
      });

      // Store first 100 observation IDs for retrieval testing
      if (i < 100) {
        capturedObsIds.push(obsId);
      }

      if (i % 100 === 0) {
        process.stdout.write(`   Progress: ${i}/${obsCount}\r`);
      }
    }

    const captureTime = Date.now() - captureStart;
    const throughput = (obsCount / captureTime) * 1000;
    console.log(`\n✅ Captured ${obsCount} observations`);
    console.log(`   Total time: ${captureTime}ms`);
    console.log(`   Throughput: ${throughput.toFixed(2)} ops/sec`);
    assert.ok(throughput > 100, 'Should achieve at least 100 ops/sec');

    await sleep(1000);  // Wait for writes to flush

    console.log('\n4️⃣ Measuring observation retrieval latency...');
    const retrievalTimes = [];

    // Use captured observation IDs from earlier
    const testObsIds = capturedObsIds.slice(0, 100);

    for (const obsId of testObsIds) {
      const s = Date.now();
      await addon.getObservation(obsId);
      const e = Date.now();
      retrievalTimes.push(e - s);
    }

    const avgRetrievalTime = retrievalTimes.reduce((a, b) => a + b, 0) / retrievalTimes.length;
    console.log(`✅ Retrieved ${testObsIds.length} observations`);
    console.log(`   Average latency: ${avgRetrievalTime.toFixed(2)}ms`);
    assert.ok(avgRetrievalTime < 50, 'Average retrieval should be under 50ms');

    console.log('\n5️⃣ Measuring timeline query performance...');
    const timelineTimes = [];
    for (let i = 0; i < 50; i++) {
      const s = Date.now();
      await addon.getTimeline(sessions[i]);
      const e = Date.now();
      timelineTimes.push(e - s);
    }

    const avgTimelineTime = timelineTimes.reduce((a, b) => a + b, 0) / timelineTimes.length;
    console.log(`✅ Queried 50 timelines`);
    console.log(`   Average: ${avgTimelineTime.toFixed(2)}ms`);
    assert.ok(avgTimelineTime < 100, 'Average timeline query should be under 100ms');

    console.log('\n6️⃣ Measuring search performance...');
    const searchTimes = [];
    const searchTerms = ['performance', 'test', 'message', 'content', 'timestamp'];

    for (let i = 0; i < 50; i++) {
      const term = searchTerms[i % searchTerms.length];
      const s = Date.now();
      await addon.searchMemories(term, 10);
      const e = Date.now();
      searchTimes.push(e - s);
    }

    const avgSearchTime = searchTimes.reduce((a, b) => a + b, 0) / searchTimes.length;
    console.log(`✅ Executed 50 searches`);
    console.log(`   Average: ${avgSearchTime.toFixed(2)}ms`);
    assert.ok(avgSearchTime < 200, 'Average search should be under 200ms');

    console.log('\n7️⃣ Measuring memory usage...');
    const memAfter = formatMemoryUsage();
    console.log(`   Memory after operations:`, memAfter);

    console.log('\n8️⃣ Checking database file size...');
    const dbStats = fs.statSync(dbPath);
    console.log(`✅ Database file: ${dbStats.size} bytes (${(dbStats.size / 1024).toFixed(2)} KB)`);

    console.log('\n9️⃣ Measuring session listing performance...');
    const listTimes = [];
    for (let i = 0; i < 20; i++) {
      const s = Date.now();
      await addon.listSessions(null);
      const e = Date.now();
      listTimes.push(e - s);
    }

    const avgListTime = listTimes.reduce((a, b) => a + b, 0) / listTimes.length;
    console.log(`✅ Listed sessions 20 times`);
    console.log(`   Average: ${avgListTime.toFixed(2)}ms`);

    console.log('\n1️⃣0️⃣ Measuring health check latency...');
    const healthTimes = [];
    for (let i = 0; i < 100; i++) {
      const s = Date.now();
      await addon.healthCheck();
      const e = Date.now();
      healthTimes.push(e - s);
    }

    const avgHealthTime = healthTimes.reduce((a, b) => a + b, 0) / healthTimes.length;
    console.log(`✅ Health check 100 times`);
    console.log(`   Average: ${avgHealthTime.toFixed(2)}ms`);
    assert.ok(avgHealthTime < 10, 'Health check should be very fast');

    console.log('\n1️⃣1️⃣ Stopping daemon...');
    await addon.stopDaemon(pid);
    console.log('✅ Daemon stopped');

    // Performance summary
    console.log('\n📊 Performance Summary:');
    console.log('═══════════════════════════════════════');
    console.log(`Daemon startup:           ${startupTime}ms`);
    console.log(`Session creation (avg):   ${avgSessionTime.toFixed(2)}ms`);
    console.log(`Observation throughput:   ${throughput.toFixed(2)} ops/sec`);
    console.log(`Observation retrieval:    ${avgRetrievalTime.toFixed(2)}ms`);
    console.log(`Timeline query (avg):     ${avgTimelineTime.toFixed(2)}ms`);
    console.log(`Search (avg):             ${avgSearchTime.toFixed(2)}ms`);
    console.log(`Health check (avg):       ${avgHealthTime.toFixed(2)}ms`);
    console.log('═══════════════════════════════════════');

    console.log('\n✅ All performance tests passed!');

    return {
      success: true,
      performance: {
        startupTime,
        avgSessionTime,
        throughput,
        avgRetrievalTime,
        avgTimelineTime,
        avgSearchTime,
        avgHealthTime
      },
      dbPath
    };

  } catch (err) {
    console.error('\n❌ Test failed:', err.message);
    console.error(err.stack);
    process.exit(1);
  }
}

// Run tests
testPerformance()
  .then(result => {
    if (result.success) {
      console.log('\n✅ Performance test suite completed successfully');
      console.log('\n🎯 Performance Goals:');
      console.log(`   ✓ Startup < 5s: ${result.performance.startupTime}ms`);
      console.log(`   ✓ Throughput > 100 ops/s: ${result.performance.throughput.toFixed(2)} ops/s`);
      console.log(`   ✓ Retrieval < 50ms: ${result.performance.avgRetrievalTime.toFixed(2)}ms`);
      process.exit(0);
    }
  })
  .catch(err => {
    console.error('\n❌ Performance test suite failed:', err);
    process.exit(1);
  });
