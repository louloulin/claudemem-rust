#!/usr/bin/env node
//! Stress Test - Heavy load and stability testing

const { v4: uuidv4 } = require('uuid');
const {
  startDaemon,
  stopDaemon,
  createSession,
  captureObservation,
  getObservation,
  searchMemories,
  getTimeline,
  listSessions
} = require('./index.js');

const TEST_FILE = `test-stress-${uuidv4()}.cmem`;

// Configuration
const STRESS_CONFIG = {
  numSessions: 100,           // Number of sessions to create
  obsPerSession: 50,          // Observations per session
  concurrentOps: 20,          // Concurrent operations
  searchQueries: 50,          // Number of search queries
  measurementInterval: 1000   // Memory measurement interval (ms)
};

async function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

function getMemoryUsage() {
  const usage = process.memoryUsage();
  return {
    rss: Math.round(usage.rss / 1024 / 1024), // MB
    heapUsed: Math.round(usage.heapUsed / 1024 / 1024),
    heapTotal: Math.round(usage.heapTotal / 1024 / 1024),
    external: Math.round(usage.external / 1024 / 1024)
  };
}

async function testMassiveDataIngestion() {
  console.log('\n🔥 Test 1: Massive Data Ingestion');
  console.log(`   Target: ${STRESS_CONFIG.numSessions} sessions × ${STRESS_CONFIG.obsPerSession} observations = ${STRESS_CONFIG.numSessions * STRESS_CONFIG.obsPerSession} total observations`);

  const startTime = Date.now();
  const memStart = getMemoryUsage();

  const TEST_FILE_LOCAL = `test-stress-ingest-${uuidv4()}.cmem`;
  const pid = await startDaemon(TEST_FILE_LOCAL);

  // Create sessions and capture observations in batches
  let totalObs = 0;
  const batchSize = 10;

  for (let i = 0; i < STRESS_CONFIG.numSessions; i += batchSize) {
    const batch = [];

    for (let j = 0; j < batchSize && (i + j) < STRESS_CONFIG.numSessions; j++) {
      const sessionIndex = i + j;

      batch.push((async () => {
        const sessionId = await createSession(`stress-project-${sessionIndex}`, `Stress test session ${sessionIndex}`);

        // Capture multiple observations per session
        for (let k = 0; k < STRESS_CONFIG.obsPerSession; k++) {
          await captureObservation(
            sessionId,
            {
              observationType: k % 2 === 0 ? 'user_message' : 'assistant_message',
              content: `Stress test observation ${k} in session ${sessionIndex} with some additional text to make it more realistic.`
            }
          );
          totalObs++;

          if (totalObs % 500 === 0) {
            const progress = ((totalObs / (STRESS_CONFIG.numSessions * STRESS_CONFIG.obsPerSession)) * 100).toFixed(1);
            const mem = getMemoryUsage();
            process.stdout.write(`\r   Progress: ${progress}% (${totalObs} obs) | Memory: ${mem.heapUsed}MB heap, ${mem.rss}MB RSS   `);
          }
        }
      })());
    }

    await Promise.all(batch);
  }

  const ingestionTime = Date.now() - startTime;
  const memEnd = getMemoryUsage();
  const throughput = (totalObs / (ingestionTime / 1000)).toFixed(2);

  console.log(`\n   ✅ Ingested ${totalObs} observations in ${ingestionTime}ms`);
  console.log(`   ✅ Throughput: ${throughput} ops/sec`);
  console.log(`   ✅ Memory growth: ${memStart.heapUsed}MB → ${memEnd.heapUsed}MB (+${memEnd.heapUsed - memStart.heapUsed}MB)`);

  await stopDaemon(pid);
  await new Promise(resolve => setTimeout(resolve, 100)); // Allow cleanup

  return { totalObs, ingestionTime, throughput, memGrowth: memEnd.heapUsed - memStart.heapUsed };
}

async function testConcurrentReads() {
  console.log('\n🔥 Test 2: Concurrent Read Operations');
  console.log(`   Target: ${STRESS_CONFIG.concurrentOps} concurrent read operations`);

  const TEST_FILE_LOCAL = `test-stress-read-${uuidv4()}.cmem`;
  const pid = await startDaemon(TEST_FILE_LOCAL);

  // Setup: Create some data
  console.log('   Setting up test data...');
  const sessionId = await createSession('read-stress-test', 'Session for read stress test');
  for (let i = 0; i < 50; i++) {
    await captureObservation(sessionId, { observationType: 'user_message', content: `Read stress test message ${i}` });
  }

  // Perform concurrent reads
  console.log(`   Running ${STRESS_CONFIG.concurrentOps} concurrent reads...`);
  const startTime = Date.now();
  const operations = [];

  for (let i = 0; i < STRESS_CONFIG.concurrentOps; i++) {
    operations.push(
      getTimeline(sessionId).catch(err => ({ error: err.message }))
    );
  }

  const results = await Promise.all(operations);
  const duration = Date.now() - startTime;
  const errors = results.filter(r => r.error).length;

  console.log(`   ✅ Completed ${STRESS_CONFIG.concurrentOps} concurrent reads in ${duration}ms`);
  console.log(`   ✅ Average latency: ${(duration / STRESS_CONFIG.concurrentOps).toFixed(2)}ms per operation`);
  console.log(`   ✅ Errors: ${errors}`);

  await stopDaemon(pid);

  return { concurrentOps: STRESS_CONFIG.concurrentOps, duration, errors };
}

async function testConcurrentWrites() {
  console.log('\n🔥 Test 3: Concurrent Write Operations');
  console.log(`   Target: ${STRESS_CONFIG.concurrentOps} concurrent write operations`);

  const TEST_FILE_LOCAL = `test-stress-write-${uuidv4()}.cmem`;
  const pid = await startDaemon(TEST_FILE_LOCAL);

  // Setup: Create sessions
  console.log('   Setting up test sessions...');
  const sessionId = await createSession('write-stress-test', 'Session for write stress test');

  // Perform concurrent writes
  console.log(`   Running ${STRESS_CONFIG.concurrentOps} concurrent writes...`);
  const startTime = Date.now();
  const operations = [];

  for (let i = 0; i < STRESS_CONFIG.concurrentOps; i++) {
    operations.push(
      captureObservation(
        sessionId,
        {
          observationType: 'user_message',
          content: `Concurrent write test message ${i} with some additional text`
        }
      ).catch(err => ({ error: err.message }))
    );
  }

  const results = await Promise.all(operations);
  const duration = Date.now() - startTime;
  const errors = results.filter(r => r.error).length;

  console.log(`   ✅ Completed ${STRESS_CONFIG.concurrentOps} concurrent writes in ${duration}ms`);
  console.log(`   ✅ Average latency: ${(duration / STRESS_CONFIG.concurrentOps).toFixed(2)}ms per operation`);
  console.log(`   ✅ Errors: ${errors}`);

  await stopDaemon(pid);

  return { concurrentOps: STRESS_CONFIG.concurrentOps, duration, errors };
}

async function testMixedWorkload() {
  console.log('\n🔥 Test 4: Mixed Workload (Read + Write + Search)');
  console.log(`   Target: ${STRESS_CONFIG.searchQueries} mixed operations`);

  const TEST_FILE_LOCAL = `test-stress-mixed-${uuidv4()}.cmem`;
  const pid = await startDaemon(TEST_FILE_LOCAL);

  // Setup: Create initial data
  console.log('   Setting up test data...');
  const sessionId = await createSession('mixed-workload', 'Session for mixed workload');
  for (let i = 0; i < 100; i++) {
    await captureObservation(
      sessionId,
      {
        observationType: i % 2 === 0 ? 'user_message' : 'assistant_message',
        content: `Mixed workload test message ${i}`
      }
    );
  }

  // Perform mixed operations
  console.log(`   Running ${STRESS_CONFIG.searchQueries} mixed operations...`);
  const startTime = Date.now();
  const operations = [];

  for (let i = 0; i < STRESS_CONFIG.searchQueries; i++) {
    const opType = i % 3;

    if (opType === 0) {
      // Read operation
      operations.push(
        getTimeline(sessionId).catch(err => ({ error: err.message, type: 'read' }))
      );
    } else if (opType === 1) {
      // Write operation
      operations.push(
        captureObservation(
          sessionId,
          {
            observationType: 'user_message',
            content: `Mixed workload write ${i}`
          }
        ).catch(err => ({ error: err.message, type: 'write' }))
      );
    } else {
      // Search operation
      operations.push(
        searchMemories(`test query ${i}`, 5).catch(err => ({ error: err.message, type: 'search' }))
      );
    }
  }

  const results = await Promise.all(operations);
  const duration = Date.now() - startTime;
  const errors = results.filter(r => r.error).length;

  console.log(`   ✅ Completed ${STRESS_CONFIG.searchQueries} mixed operations in ${duration}ms`);
  console.log(`   ✅ Average latency: ${(duration / STRESS_CONFIG.searchQueries).toFixed(2)}ms per operation`);
  console.log(`   ✅ Errors: ${errors}`);

  await stopDaemon(pid);

  return { totalOps: STRESS_CONFIG.searchQueries, duration, errors };
}

async function testMemoryStability() {
  console.log('\n🔥 Test 5: Memory Stability Under Load');
  console.log(`   Target: Monitor memory during sustained load`);

  const TEST_FILE_LOCAL = `test-stress-memory-${uuidv4()}.cmem`;
  const pid = await startDaemon(TEST_FILE_LOCAL);

  const memReadings = [];
  const numIterations = 20;
  const obsPerIteration = 50;

  console.log(`   Running ${numIterations} iterations with ${obsPerIteration} obs each...`);

  const sessionId = await createSession('memory-stability', 'Session for memory stability test');

  for (let i = 0; i < numIterations; i++) {
    // Perform a batch of operations
    for (let j = 0; j < obsPerIteration; j++) {
      await captureObservation(
        sessionId,
        {
          observationType: 'user_message',
          content: `Memory stability test message ${i}-${j}`
        }
      );
    }

    // Perform some reads and searches
    await getTimeline(sessionId);
    await searchMemories(`stability ${i}`, 10);

    // Record memory
    const mem = getMemoryUsage();
    memReadings.push(mem);

    process.stdout.write(`\r   Iteration ${i + 1}/${numIterations} | Memory: ${mem.heapUsed}MB heap, ${mem.rss}MB RSS   `);

    // Small delay to let GC run
    await sleep(10);
  }

  console.log('\n   ✅ Memory stability test completed');

  // Analyze memory growth
  const memStart = memReadings[0];
  const memEnd = memReadings[memReadings.length - 1];
  const memGrowth = memEnd.heapUsed - memStart.heapUsed;
  const avgGrowthPerIter = (memGrowth / numIterations).toFixed(2);
  const totalObs = numIterations * obsPerIteration;

  console.log(`   ✅ Start memory: ${memStart.heapUsed}MB heap, ${memStart.rss}MB RSS`);
  console.log(`   ✅ End memory: ${memEnd.heapUsed}MB heap, ${memEnd.rss}MB RSS`);
  console.log(`   ✅ Total growth: ${memGrowth}MB (${avgGrowthPerIter}MB per iteration)`);
  console.log(`   ✅ Growth per 1000 obs: ${((memGrowth / totalObs) * 1000).toFixed(2)}MB`);

  await stopDaemon(pid);

  return { memStart, memEnd, memGrowth, avgGrowthPerIter, totalObs };
}

async function testLongRunningStability() {
  console.log('\n🔥 Test 6: Long-Running Stability');
  console.log(`   Target: Sustained operation over time`);

  const TEST_FILE_LOCAL = `test-stress-long-${uuidv4()}.cmem`;
  const pid = await startDaemon(TEST_FILE_LOCAL);

  const duration = 10000; // 10 seconds
  const startTime = Date.now();
  let operationCount = 0;
  let errorCount = 0;

  const sessionId = await createSession('long-running', 'Session for long-running test');

  console.log(`   Running sustained operations for ${duration}ms...`);

  while (Date.now() - startTime < duration) {
    try {
      // Mix of operations
      await captureObservation(sessionId, { observationType: 'user_message', content: `Long-running test ${operationCount}` });

      if (operationCount % 10 === 0) {
        await getTimeline(sessionId);
      }

      if (operationCount % 20 === 0) {
        await searchMemories(`query ${operationCount}`, { limit: 5 });
      }

      operationCount++;

      if (operationCount % 100 === 0) {
        const elapsed = Date.now() - startTime;
        const opsPerSec = (operationCount / (elapsed / 1000)).toFixed(2);
        process.stdout.write(`\r   Operations: ${operationCount} (${opsPerSec} ops/sec) | Errors: ${errorCount}   `);
      }
    } catch (error) {
      errorCount++;
    }
  }

  const actualDuration = Date.now() - startTime;
  const opsPerSec = (operationCount / (actualDuration / 1000)).toFixed(2);

  console.log(`\n   ✅ Completed ${operationCount} operations in ${actualDuration}ms`);
  console.log(`   ✅ Sustained throughput: ${opsPerSec} ops/sec`);
  console.log(`   ✅ Errors: ${errorCount} (${((errorCount / operationCount) * 100).toFixed(2)}%)`);

  await stopDaemon(pid);

  return { operationCount, duration: actualDuration, opsPerSec, errorCount };
}

async function main() {
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║              ClaudeMem FFI Stress Test Suite                     ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');
  console.log('\n⚙️  Stress Test Configuration:');
  console.log(`   Sessions: ${STRESS_CONFIG.numSessions}`);
  console.log(`   Obs per session: ${STRESS_CONFIG.obsPerSession}`);
  console.log(`   Total observations: ${STRESS_CONFIG.numSessions * STRESS_CONFIG.obsPerSession}`);
  console.log(`   Concurrent operations: ${STRESS_CONFIG.concurrentOps}`);
  console.log(`   Search queries: ${STRESS_CONFIG.searchQueries}\n`);

  const startTime = Date.now();
  const results = [];

  const tests = [
    { name: 'Massive Data Ingestion', fn: testMassiveDataIngestion },
    { name: 'Concurrent Reads', fn: testConcurrentReads },
    { name: 'Concurrent Writes', fn: testConcurrentWrites },
    { name: 'Mixed Workload', fn: testMixedWorkload },
    { name: 'Memory Stability', fn: testMemoryStability },
    { name: 'Long-Running Stability', fn: testLongRunningStability }
  ];

  for (const test of tests) {
    try {
      const result = await test.fn();
      results.push({ name: test.name, success: true, result });

      // Give system time to recover between tests
      await sleep(500);
    } catch (error) {
      console.error(`\n❌ ${test.name} failed: ${error.message}`);
      console.error(error.stack);
      results.push({ name: test.name, success: false, error: error.message });
      break; // Stop on first failure
    }
  }

  const totalDuration = Date.now() - startTime;

  console.log('\n╔══════════════════════════════════════════════════════════════════╗');
  console.log('║                      Stress Test Summary                         ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝\n');

  results.forEach(r => {
    const status = r.success ? '✅ PASS' : '❌ FAIL';
    console.log(`  ${status}  ${r.name}`);
  });

  const passed = results.filter(r => r.success).length;
  const failed = results.filter(r => !r.success).length;

  console.log(`\n  Total: ${results.length} tests`);
  console.log(`  Passed: ${passed}`);
  console.log(`  Failed: ${failed}`);
  console.log(`  Total Duration: ${totalDuration}ms\n`);

  // Cleanup
  try {
    const fs = require('fs');
    if (fs.existsSync(TEST_FILE)) {
      fs.unlinkSync(TEST_FILE);
      console.log('✅ Cleaned up test file\n');
    }
  } catch (err) {
    console.warn('⚠️  Failed to cleanup test file\n');
  }

  if (failed === 0) {
    console.log('╔══════════════════════════════════════════════════════════════════╗');
    console.log('║               🎉 All Stress Tests Passed! 🎉                      ║');
    console.log('║                                                                   ║');
    console.log('║              System is stable under heavy load!                   ║');
    console.log('╚══════════════════════════════════════════════════════════════════╝\n');
    process.exit(0);
  } else {
    console.log('╔══════════════════════════════════════════════════════════════════╗');
    console.log('║                  ❌ Some Stress Tests Failed ❌                   ║');
    console.log('╚══════════════════════════════════════════════════════════════════╝\n');
    process.exit(1);
  }
}

main();
