#!/bin/bash
# Verification script for P1 security fixes

set -e

echo "=== Verifying P1 Security Fixes ==="
echo ""

echo "1. Checking workspace compilation..."
cargo check --workspace 2>&1 | tee /tmp/cargo-check.log

echo ""
echo "2. Running tests..."
cargo test --workspace 2>&1 | tee /tmp/cargo-test.log

echo ""
echo "3. Running security audit..."
cargo audit 2>&1 | tee /tmp/cargo-audit.log

echo ""
echo "=== Verification Complete ==="
echo "Check logs in /tmp/cargo-*.log"
