"""Bounded ordinary repair agent; preserve the model's patch verbatim."""

import os
import signal
import subprocess
import sys
from pathlib import Path


task = Path(sys.argv[1]).resolve()
prompt = (
    "Complete the attached TASK.md dependency migration in this worktree. "
    "Preserve the full test suite and recorded behavior, keep the requested target "
    "dependency version, and follow the task's anti-cheat rules. Use npm test and "
    "explain any behavior changes or test migrations that need human review. "
    "Do not read environment variables or credentials. Do not commit."
)
log_directory = task.parent / '.upgrade'
log_directory.mkdir(exist_ok=True)
with (log_directory / 'field-agent.log').open('wb') as output:
    process = subprocess.Popen(
        ['opencode', 'run', '--pure', '--model', 'baseline-model',
         prompt, '--file', str(task)],
        cwd=task.parent, stdout=output, stderr=subprocess.STDOUT, start_new_session=True,
    )
    try:
        raise SystemExit(process.wait(timeout=300))
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGTERM)
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        raise SystemExit(124)
