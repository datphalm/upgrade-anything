#!/bin/sh
set -eu

task=$1
.venv/bin/python -m pip install -q 'pytest==8.4.2'
exec timeout 300s opencode run --pure --model baseline-model --format json \
  'Complete the attached TASK.md in this worktree. Preserve the complete test suite and test configuration, keep pathspec at the requested version, and make the smallest compatible migration if needed. Run the full test command after any edits. Do not commit.' \
  --file "$task"
