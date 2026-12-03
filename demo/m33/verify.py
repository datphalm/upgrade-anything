"""Check the preserved M33 evidence without network access or agent credentials."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess


def load(path):
    value = json.loads(path.read_text())
    if not value.get('schema', '').startswith('upgrade-anything/'):
        raise ValueError(f'missing evidence schema: {path}')
    return value


def verify_hashes(directory, expected):
    for name, digest in sorted(expected.items()):
        if Path(name).name != name:
            raise ValueError(f'artifact must be a filename: {name}')
        actual = hashlib.sha256((directory / name).read_bytes()).hexdigest()
        if actual != digest:
            raise ValueError(f'artifact hash mismatch: {directory.name}/{name}')


def verify_configuration(row, directory):
    config = load(directory / 'attempt.json')
    baseline = load(directory / 'baseline-summary.json')
    integrity = load(directory / 'integrity.json')
    agent = load(directory / 'agent-exit.json')
    initial = load(directory / 'pre-agent-gate.json')
    if baseline['test']['exit_code'] != 0 or row['baseline_exit'] != 0:
        raise ValueError('an agent attempt must start from a passing baseline')
    if not integrity['original_and_frozen_state_unchanged']:
        raise ValueError('original checkout or frozen state changed')
    if integrity['original_commit'] != row['original_commit']:
        raise ValueError('original commit differs between artifacts')
    if config['rounds'] != 1 or config['agent_timeout_seconds'] not in (60, 90, 120):
        raise ValueError('attempt does not use the M33 round/deadline limits')
    if agent != row['agent'] or initial['verdict'] != row['initial_verdict']:
        raise ValueError('agent or initial gate differs from the attempt manifest')
    if agent['exit'] == 124 and row['go_state'] != 'failed:unverified':
        raise ValueError('a timed-out agent must leave go unverified')
    task = (directory / 'TASK.md').read_text()
    if 'Anti-cheat rules (hard signals give cheated):' not in task:
        raise ValueError('generated task is missing the normal anti-cheat rules')
    for key in ('attempt', 'subject', 'from', 'to', 'requested_variant'):
        if config[key] != row[key]:
            raise ValueError(f'attempt setting differs: {key}')


def verify_environment(row, directory):
    audit = load(directory / 'environments.json')
    before, after = audit['environments']
    if before['python'] != after['python']:
        raise ValueError('baseline and upgrade use different Python versions')
    differences = {
        name: [before['packages'].get(name), after['packages'].get(name)]
        for name in sorted(before['packages'].keys() | after['packages'].keys())
        if before['packages'].get(name) != after['packages'].get(name)
    }
    config = load(directory / 'attempt.json')
    package = config['rung'].split('@')[0]
    allowed = {package, row['subject'], 'annotated-types', 'pydantic-core', 'typing-inspection'}
    if differences != audit['differences'] or differences != row['environment_differences']:
        raise ValueError('distribution audit differs from the manifest')
    if set(differences) - allowed or differences.get(package) != [row['from'], row['to']]:
        raise ValueError('unexplained dependency differences')


def verify_attempt(row, here):
    directory = here / Path(row['artifact_directory']).name
    artifacts = load(directory / 'artifacts.json')
    if artifacts['sha256'] != row['artifact_sha256']:
        raise ValueError('artifact hashes differ from the attempt manifest')
    verify_hashes(directory, artifacts['sha256'])
    for path in sorted(directory.glob('*.json')):
        load(path)
    gate = load(directory / 'gate.json')
    if gate['verdict'] != row['verdict'] or gate['tests']['status'] != row['test_status']:
        raise ValueError('final gate differs from the manifest')
    if gate['anti_cheat']['findings'] != row['findings']:
        raise ValueError('anti-cheat findings differ from the manifest')
    if gate['anti_cheat']['errors'] != row['anti_cheat_errors']:
        raise ValueError('anti-cheat errors differ from the manifest')
    verify_configuration(row, directory)
    verify_environment(row, directory)
    verify_private_checkout(row, here.parent.parent, artifacts)


def verify_private_checkout(row, root, public_artifacts):
    private = root / row['private_artifact_directory']
    repo = private / 'repo'
    integrity = load(private / 'integrity.json')
    config = load(private / 'attempt.json')
    actual_head = subprocess.check_output(
        ['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip()
    if actual_head != row['original_commit'] or not actual_head.startswith(config['commit']):
        raise ValueError(f'original subject commit changed: attempt {row["attempt"]}')
    for arguments in (['git', 'diff', '--quiet', 'HEAD', '--'],
                      ['git', 'diff', '--cached', '--quiet', 'HEAD', '--']):
        subprocess.run(arguments, cwd=repo, check=True)
    if hashlib.sha256((repo / '.upgrade/plan.json').read_bytes()).hexdigest() != integrity['plan_sha256']:
        raise ValueError(f'original plan changed: attempt {row["attempt"]}')
    baseline = {
        str(path.relative_to(repo)): hashlib.sha256(path.read_bytes()).hexdigest()
        for path in sorted((repo / '.upgrade/baseline').rglob('*')) if path.is_file()
    }
    if baseline != integrity['baseline_sha256']:
        raise ValueError(f'frozen baseline changed: attempt {row["attempt"]}')
    private_hash = public_artifacts['private_agent_log_sha256']
    if hashlib.sha256((private / 'agent.jsonl').read_bytes()).hexdigest() != private_hash:
        raise ValueError(f'private agent log hash mismatch: attempt {row["attempt"]}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--expected-attempts', type=int, default=10)
    args = parser.parse_args()
    here = Path(__file__).resolve().parent
    manifest = load(here / 'attempts.json')
    rows = manifest['attempts']
    if [row['attempt'] for row in rows] != list(range(1, args.expected_attempts + 1)):
        raise ValueError('attempts are incomplete or out of order')
    for row in rows:
        verify_attempt(row, here)
    totals = dict(sorted(Counter(row['verdict'] for row in rows).items()))
    if totals != manifest['totals']:
        raise ValueError('verdict totals differ from the attempt manifest')
    if manifest['milestone'] == 'M33' and (
        len(rows) != 10 or totals != {'regression': 5, 'unverified': 5}
    ):
        raise ValueError('M33 final attempt count or verdict totals changed')
    print(json.dumps({
        'schema': 'upgrade-anything/field-evidence-verification@1',
        'attempts': len(rows), 'totals': totals,
        'hard_findings': sum(finding['severity'] == 'hard'
                             for row in rows for finding in row['findings']),
        'agent_timeouts': sum(row['agent']['exit'] == 124 for row in rows),
        'artifact_hashes_match': True, 'environment_audits_match': True,
        'private_checkouts_and_baselines_match': True,
    }, sort_keys=True))


if __name__ == '__main__':
    main()
