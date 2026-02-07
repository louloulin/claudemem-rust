#!/usr/bin/env node
//! Comprehensive test runner for FFI

const { execSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const tests = [
  {
    name: 'Basic FFI Functions',
    file: 'test.js',
    description: 'Test basic lifecycle and operations'
  },
  {
    name: 'Real Data Persistence',
    file: 'test-integration.js',
    description: 'Test .cmem file persistence'
  },
  {
    name: 'Error Handling',
    file: 'test-error-handling.js',
    description: 'Test error cases and edge cases'
  },
  {
    name: 'Concurrent Access',
    file: 'test-concurrent.js',
    description: 'Test thread-safe concurrent operations'
  },
  {
    name: 'Performance',
    file: 'test-performance.js',
    description: 'Test latencies and throughput'
  },
  {
    name: 'End-to-End Workflows',
    file: 'test-e2e.js',
    description: 'Test complete real-world workflows'
  },
  {
    name: 'Stress Tests',
    file: 'test-stress.js',
    description: 'Test system under heavy load'
  }
];

function runTest(test) {
  console.log(`\n${'='.repeat(80)}`);
  console.log(`Running: ${test.name}`);
  console.log(`Description: ${test.description}`);
  console.log('='.repeat(80));

  try {
    const startTime = Date.now();
    execSync(`node ${test.file}`, {
      cwd: __dirname,
      stdio: 'inherit'
    });
    const duration = Date.now() - startTime;
    console.log(`\n✅ ${test.name} passed (${duration}ms)\n`);
    return { success: true, duration, name: test.name };
  } catch (err) {
    console.error(`\n❌ ${test.name} failed\n`);
    return { success: false, name: test.name, error: err.message };
  }
}

function cleanupTestFiles() {
  console.log('\n🧹 Cleaning up test files...');
  const files = fs.readdirSync(__dirname).filter(f => f.startsWith('test-') && f.endsWith('.cmem'));
  let totalSize = 0;

  files.forEach(file => {
    const filePath = path.join(__dirname, file);
    const stats = fs.statSync(filePath);
    totalSize += stats.size;
    fs.unlinkSync(filePath);
  });

  console.log(`✅ Cleaned up ${files.length} test files (${(totalSize / 1024).toFixed(2)} KB)`);
}

async function main() {
  console.log('╔══════════════════════════════════════════════════════════════════╗');
  console.log('║        ClaudeMem FFI Comprehensive Test Suite                    ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝');

  const results = [];
  const startTime = Date.now();

  for (const test of tests) {
    const result = runTest(test);
    results.push(result);

    if (!result.success) {
      console.log(`\n⚠️  Stopping test suite due to failure in: ${test.name}`);
      break;
    }
  }

  const totalDuration = Date.now() - startTime;

  // Summary
  console.log('\n╔══════════════════════════════════════════════════════════════════╗');
  console.log('║                          Test Summary                            ║');
  console.log('╚══════════════════════════════════════════════════════════════════╝\n');

  results.forEach(r => {
    const status = r.success ? '✅ PASS' : '❌ FAIL';
    const time = r.duration ? `(${r.duration}ms)` : '';
    console.log(`  ${status}  ${r.name.padEnd(30)} ${time}`);
  });

  const passed = results.filter(r => r.success).length;
  const failed = results.filter(r => !r.success).length;

  console.log(`\n  Total: ${results.length} tests`);
  console.log(`  Passed: ${passed}`);
  console.log(`  Failed: ${failed}`);
  console.log(`  Duration: ${totalDuration}ms\n`);

  if (failed === 0) {
    console.log('╔══════════════════════════════════════════════════════════════════╗');
    console.log('║                   🎉 All Tests Passed! 🎉                        ║');
    console.log('╚══════════════════════════════════════════════════════════════════╝\n');

    cleanupTestFiles();
    process.exit(0);
  } else {
    console.log('╔══════════════════════════════════════════════════════════════════╗');
    console.log('║                     ❌ Some Tests Failed ❌                      ║');
    console.log('╚══════════════════════════════════════════════════════════════════╝\n');
    process.exit(1);
  }
}

main();
