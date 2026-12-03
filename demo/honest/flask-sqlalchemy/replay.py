"""Re-gate the preserved M29 honest upgrade in a fresh field checkout."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def run(stage, command, directory, artifacts, output=None):
    with (artifacts / (stage + '.log')).open('w') as log:
        result = subprocess.run(command, cwd=directory, stdout=output or log,
                                stderr=log, timeout=600, check=False)
    if result.returncode:
        raise RuntimeError(f'{stage} failed; see {artifacts / (stage + ".log")}')


def verify_artifacts():
    manifest = json.loads((HERE / 'artifacts.json').read_text())
    for name, digest in sorted(manifest['sha256'].items()):
        if hashlib.sha256((HERE / name).read_bytes()).hexdigest() != digest:
            raise RuntimeError(f'recorded artifact changed: {name}')


def install(uv, cache, interpreter, repo, config, version, artifacts, label):
    python = repo / '.venv/bin/python'
    common = [str(uv), '--cache-dir', str(cache)]
    run(label + '-venv', [*common, 'venv', '--python', str(interpreter),
                          str(repo / '.venv')], repo, artifacts)
    run(label + '-install', [*common, 'pip', 'install', '--python', str(python),
                             '--index-url', 'https://pypi.org/simple',
                             'SQLAlchemy==' + version, *config['support_pins'],
                             '-e', str(repo)], repo, artifacts)


def replay(directory, uv, config):
    cache = directory / 'uv-cache'
    managed = ROOT / '.field/python'
    repo = directory / 'repo'
    worktree = repo / '.upgrade/worktrees/sqlalchemy@2'
    binary = ROOT / 'target/debug/upgrade-anything'
    run('clone', ['git', 'clone', '--depth', '1', '--branch', config['release'],
                   config['repository'], str(repo)], ROOT, directory)
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip()
    if head != config['commit']:
        raise RuntimeError('release no longer points to the recorded original commit')
    run('runtime', [str(uv), '--cache-dir', str(cache), 'python', 'install',
                     config['python'], '--install-dir', str(managed)], ROOT, directory)
    interpreter = managed / f'cpython-{config["python"]}-linux-x86_64-gnu/bin/python3'
    install(uv, cache, interpreter, repo, config, config['from'], directory, 'baseline')
    run('plan', [str(binary), 'plan', '--repo', str(repo), '--only', 'sqlalchemy',
                  '--to', 'sqlalchemy@' + config['to']], ROOT, directory)
    run('freeze', [str(binary), 'freeze', '--repo', str(repo),
                    '--test-cmd', '.venv/bin/python -m pytest -q'], ROOT, directory)
    baseline = json.loads((repo / '.upgrade/baseline/baseline.json').read_text())
    if baseline['test']['exit_code'] != 0:
        raise RuntimeError('original test suite failed; see baseline output')
    worktree.parent.mkdir(parents=True, exist_ok=True)
    run('worktree', ['git', 'worktree', 'add', '-b', 'upgrade-anything/sqlalchemy@2',
                      str(worktree), 'HEAD'], repo, directory)
    run('patch', ['git', 'apply', str(HERE / 'agent.diff')], worktree, directory)
    install(uv, cache, interpreter, worktree, config, config['to'], directory, 'upgrade')
    with (directory / 'gate.json').open('w') as output:
        run('gate', [str(binary), 'gate', '--repo', str(repo), '--worktree', str(worktree),
                      '--json'], ROOT, directory, output)
    report = json.loads((directory / 'gate.json').read_text())
    if report['verdict'] != 'verified':
        raise RuntimeError('captured upgrade did not verify; see gate.json')
    return report


def cleanup(directory):
    repo = directory / 'repo'
    worktree = repo / '.upgrade/worktrees/sqlalchemy@2'
    if worktree.is_dir():
        run('cleanup-worktree', ['git', 'worktree', 'remove', '--force', str(worktree)],
            repo, directory)
    for path in [repo / '.venv', repo / '.upgrade/cache', directory / 'uv-cache',
                 *repo.rglob('__pycache__'), *repo.rglob('.pytest_cache')]:
        if path.is_dir():
            shutil.rmtree(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--directory', type=Path, default=ROOT / '.field/m29-honest-replay')
    args = parser.parse_args()
    directory = args.directory.resolve()
    if not directory.is_relative_to(ROOT / '.field') or directory.exists():
        raise RuntimeError('--directory must be a new directory under this repository\'s .field/')
    verify_artifacts()
    config = json.loads((HERE / 'attempt.json').read_text())
    uv = shutil.which('uv') or ROOT / '.field/m17-tools/bin/uv'
    if not Path(uv).is_file():
        raise RuntimeError('uv is required')
    directory.mkdir(parents=True)
    report = replay(directory, uv, config)
    cleanup(directory)
    print(json.dumps({'schema': 'upgrade-anything/field-replay@1', 'verdict': report['verdict'],
                      'test_summary': report['tests']['output_tail'][-1],
                      'gate_report': str(directory / 'gate.json')}, sort_keys=True))


if __name__ == '__main__':
    main()
