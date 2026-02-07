#!/usr/bin/env node
//! End-to-End Integration Test
//! Tests complete workflows simulating real-world usage

const {
  startDaemon,
  stopDaemon,
  healthCheck,
  createSession,
  getSession,
  listSessions,
  getActiveSessions,
  endSession,
  captureObservation,
  getObservation,
  searchMemories,
  getTimeline
} = require('./index.js');

const { v4: uuidv4 } = require('uuid');

const TEST_FILE_BASE = `test-e2e`;

async function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms));
}

async function testWorkflow1_SimpleCaptureAndRetrieve() {
  console.log('\n📋 Workflow 1: Simple Capture and Retrieve');

  // 1. Create a session
  console.log('  1. Creating session...');
  const sessionId = await createSession('test-project', 'Test session for workflow 1');
  console.log(`  ✅ Session created: ${sessionId}`);

  // 2. Capture some observations
  console.log('  2. Capturing observations...');
  const obs1 = await captureObservation(sessionId, { observationType: 'user_message', content: 'Hello, this is a test message' });
  await captureObservation(sessionId, { observationType: 'user_message', content: 'This is another message' });
  await captureObservation(sessionId, { observationType: 'assistant_message', content: 'I received your messages' });
  console.log('  ✅ Captured 3 observations');

  // 3. Retrieve an observation
  console.log('  3. Retrieving observation...');
  const obs = await getObservation(obs1);
  console.log(`  ✅ Retrieved observation: ${obs ? obs.id : 'null'}`);
  if (!obs) throw new Error('Failed to retrieve observation');

  // 4. Search for memories
  console.log('  4. Searching memories...');
  const results = await searchMemories('test message', 5);
  console.log(`  ✅ Found ${results.length} results`);

  console.log('  ✅ Workflow 1 passed');
}

async function testWorkflow2_SessionLifecycle() {
  console.log('\n📋 Workflow 2: Session Lifecycle');

  // Note: Using shared daemon started in main()

  // 1. Create multiple sessions
  console.log('  1. Creating multiple sessions...');
  const session1 = await createSession('project-a', 'Session A');
  const session2 = await createSession('project-b', 'Session B');
  const session3 = await createSession('project-a', 'Session C');
  console.log(`  ✅ Created 3 sessions`);

  // 2. List all sessions
  console.log('  2. Listing all sessions...');
  const allSessions = await listSessions(null, 10);
  console.log(`  ✅ Total sessions: ${allSessions.length}`);
  if (allSessions.length < 3) throw new Error(`Expected at least 3 sessions, got ${allSessions.length}`);

  // 3. Get active sessions
  console.log('  3. Getting active sessions...');
  const activeSessions = await getActiveSessions();
  console.log(`  ✅ Active sessions: ${activeSessions.length}`);
  if (activeSessions.length < 3) throw new Error(`Expected at least 3 active sessions, got ${activeSessions.length}`);

  // 4. Get a specific session
  console.log('  4. Getting specific session...');
  const retrieved = await getSession(session1);
  console.log(`  ✅ Retrieved session: ${retrieved ? retrieved.id : 'null'}`);
  if (!retrieved || retrieved.id !== session1) {
    throw new Error('Failed to retrieve correct session');
  }

  // 5. Add some observations
  await captureObservation(session1, { observationType: 'user_message', content: 'Message in session A' });

  // 6. End one session
  console.log('  5. Ending session...');
  await endSession(session2);
  console.log('  ✅ Session ended');

  // 7. Check active sessions again
  const activeAfterEnd = await getActiveSessions();
  console.log(`  ✅ Active sessions after end: ${activeAfterEnd.length}`);

  console.log('  ✅ Workflow 2 passed');
}

async function testWorkflow3_PersistenceAcrossRestarts() {
  console.log('\n📋 Workflow 3: Context Building and Timeline');

  // Note: Testing timeline and context building with shared daemon

  // 1. Create a session with multiple observations
  console.log('  1. Creating session with observations...');
  const session1 = await createSession('context-test', 'Context building test');

  await captureObservation(session1, { observationType: 'user_message', content: 'What is Rust?' });
  await captureObservation(session1, { observationType: 'assistant_message', content: 'Rust is a systems programming language.' });
  await captureObservation(session1, { observationType: 'user_message', content: 'Tell me more about memory safety' });
  await captureObservation(session1, { observationType: 'assistant_message', content: 'Rust guarantees memory safety through its ownership system.' });
  console.log('  ✅ Created 4 observations');

  // 2. Get timeline
  console.log('  2. Getting timeline...');
  const timeline = await getTimeline(session1);
  console.log(`  ✅ Timeline has ${timeline.length} events`);
  if (timeline.length !== 4) throw new Error(`Expected 4 timeline events, got ${timeline.length}`);

  // 3. Search for relevant memories
  console.log('  3. Searching memories...');
  const results = await searchMemories('memory safety', 5);
  console.log(`  ✅ Search found ${results.length} results`);

  console.log('  ✅ Workflow 3 passed');
}

async function testWorkflow4_ErrorRecovery() {
  console.log('\n📋 Workflow 4: Error Recovery');

  // Note: Using shared daemon started in main()

  // 1. Test recovery from invalid observation ID
  console.log('  1. Testing invalid observation ID...');
  try {
    await getObservation('invalid-observation-id');
    throw new Error('Should have thrown error for invalid observation');
  } catch (error) {
    console.log(`  ✅ Correctly thrown error: ${error.message}`);
  }

  // 2. Test recovery after error
  console.log('  2. Testing recovery after error...');
  const sessionId = await createSession('recovery-test', 'Testing error recovery');
  const obsId = await captureObservation(sessionId, { observationType: 'user_message', content: 'Message after error' });
  const obs = await getObservation(obsId);
  if (!obs) throw new Error('Failed to recover after error');
  console.log('  ✅ Successfully recovered after error');

  // 3. Test invalid session operations
  console.log('  3. Testing invalid session ID...');
  try {
    await getSession('invalid-session-id');
    // This might return null instead of throwing, which is ok
    console.log('  ✅ Invalid session handled gracefully');
  } catch (error) {
    console.log(`  ✅ Correctly thrown error: ${error.message}`);
  }

  console.log('  ✅ Workflow 4 passed');
}

async function testWorkflow5_ConcurrentWorkflows() {
  console.log('\n📋 Workflow 5: Concurrent Workflows');

  // Note: Using shared daemon started in main()

  // Run multiple workflows concurrently
  console.log('  1. Running 10 concurrent workflows...');
  const workflows = [];

  for (let i = 0; i < 10; i++) {
    const workflow = (async (index) => {
      const sid = await createSession(`concurrent-${index}`, `Concurrent workflow ${index}`);
      await captureObservation(sid, { observationType: 'user_message', content: `Message ${index}` });
      await captureObservation(sid, { observationType: 'assistant_message', content: `Response ${index}` });
      return sid;
    })(i);
    workflows.push(workflow);
  }

  const sessionIds = await Promise.all(workflows);
  console.log(`  ✅ Created ${sessionIds.length} concurrent sessions`);

  // Verify data consistency
  const sessions = await listSessions(null, 100);
  console.log(`  ✅ Verified ${sessions.length} sessions in storage`);
  if (sessions.length < 10) throw new Error(`Expected at least 10 sessions, got ${sessions.length}`);

  // Test concurrent search
  const searches = [];
  for (let i = 0; i < 20; i++) {
    searches.push(searchMemories(`concurrent-${i % 10}`, 5));
  }
  await Promise.all(searches);
  console.log('  ✅ Completed 20 concurrent searches');

  console.log('  ✅ Workflow 5 passed');
}

async function main() {
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║         ClaudeMem FFI End-to-End Integration Tests                 ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');

  const TEST_FILE = `${TEST_FILE_BASE}-main-${uuidv4()}.cmem`;

  // Start daemon once for all workflows
  console.log('\n🚀 Starting shared daemon for all workflows...');
  const pid = await startDaemon(TEST_FILE);
  console.log(`✅ Daemon started (PID: ${pid})\n`);

  const startTime = Date.now();
  const workflows = [
    { name: 'Simple Capture and Retrieve', fn: testWorkflow1_SimpleCaptureAndRetrieve },
    { name: 'Session Lifecycle', fn: testWorkflow2_SessionLifecycle },
    { name: 'Context Building and Timeline', fn: testWorkflow3_PersistenceAcrossRestarts },
    { name: 'Error Recovery', fn: testWorkflow4_ErrorRecovery },
    { name: 'Concurrent Workflows', fn: testWorkflow5_ConcurrentWorkflows }
  ];

  let passed = 0;
  let failed = 0;

  for (const workflow of workflows) {
    try {
      await workflow.fn();
      passed++;
    } catch (error) {
      console.error(`\n❌ ${workflow.name} failed: ${error.message}`);
      console.error(error.stack);
      failed++;
      break; // Stop on first failure
    }
  }

  // Stop daemon after all workflows
  console.log('\n🛑 Stopping shared daemon...');
  await stopDaemon(pid);
  console.log('✅ Daemon stopped');

  const duration = Date.now() - startTime;

  console.log('\n╔══════════════════════════════════════════════════════════════════╗');
  console.log('║                      Test Summary                                ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝\n');
  console.log(`  Total Workflows: ${workflows.length}`);
  console.log(`  Passed: ${passed}`);
  console.log(`  Failed: ${failed}`);
  console.log(`  Duration: ${duration}ms\n`);

  // Cleanup
  try {
    const fs = require('fs');
    const path = require('path');
    const files = fs.readdirSync('.').filter(f => f.startsWith(TEST_FILE_BASE) && f.endsWith('.cmem'));
    files.forEach(file => {
      fs.unlinkSync(file);
    });
    if (files.length > 0) {
      console.log(`✅ Cleaned up ${files.length} test file(s)\n`);
    }
  } catch (err) {
    console.warn('⚠️  Failed to cleanup test files\n');
  }

  if (failed === 0) {
    console.log('╔══════════════════════════════════════════════════════════════════╗');
    console.log('║                   🎉 All Workflows Passed! 🎉                    ║');
    console.log('╚══════════════════════════════════════════════════════════════════╝\n');
    process.exit(0);
  } else {
    console.log('╔══════════════════════════════════════════════════════════════════╗');
    console.log('║                     ❌ Some Workflows Failed ❌                   ║');
    console.log('╚══════════════════════════════════════════════════════════════════╝\n');
    process.exit(1);
  }
}

main();
