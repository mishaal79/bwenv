#!/bin/bash
# Pre-test process leak detection script
#
# Usage: ./scripts/check-process-leaks.sh [--cleanup]
#
# This script detects and optionally cleans up phantom bwenv processes
# before running tests to ensure a clean state.

set -euo pipefail

CLEANUP=false

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --cleanup)
            CLEANUP=true
            shift
            ;;
        *)
            echo "Unknown option: $1"
            echo "Usage: $0 [--cleanup]"
            exit 1
            ;;
    esac
done

# Check for phantom bwenv processes
echo "🔍 Checking for phantom bwenv processes..."
PHANTOM_PROCS=$(pgrep -fl "bwenv.*(test|debug)" || true)

if [ -n "$PHANTOM_PROCS" ]; then
    echo "⚠️  WARNING: Found phantom bwenv processes:"
    echo "$PHANTOM_PROCS"

    if [ "$CLEANUP" = true ]; then
        echo "🧹 Cleaning up phantom processes..."
        pkill -9 -f "bwenv.*(test|debug)" || true
        echo "✅ Cleanup complete"
    else
        echo ""
        echo "Run with --cleanup to automatically clean these up:"
        echo "  $0 --cleanup"
        exit 1
    fi
else
    echo "✅ No phantom bwenv processes found"
fi

exit 0
