"""Verify the saved yamllint field result without network or subject packages."""

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import subprocess


ROOT = Path(__file__).resolve().parent
BASE = 'd5b6c4a6ae74d21065dbd40e2805e584ff06e483'
UPGRADED = 'b8b5cb8409376e3937e1a4ad5279d54c8de94d2d'


def load(name):
    return json.loads((ROOT / name).read_text())


def checksums():
    return {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted(ROOT.rglob('*'))
            if path.is_file() and path.name != 'checksums.json'}


def verify_sources():
    before, after = load('source-before.json'), load('source-after.json')
    upgraded = load('source-upgraded.json')
    assert before == after and before['head'] == BASE and before['status'] == ''
    assert upgraded['head'] == UPGRADED and upgraded['status'] == ''
    assert set(before['files']) == set(upgraded['files'])
    changed = [name for name in sorted(before['files'])
               if before['files'][name] != upgraded['files'][name]]
    assert changed == ['pyproject.toml', 'yamllint/config.py']
    baseline = load('baseline.json')
    assert baseline['schema'] == 'upgrade-anything/baseline@1'
    assert baseline['test']['command'] == '.venv/bin/python -m pytest -q'
    assert baseline['test']['exit_code'] == 0
    outcomes = baseline['test']['outcomes']
    assert len(outcomes) == len({entry['name'] for entry in outcomes}) == 416
    assert Counter(entry['outcome'] for entry in outcomes) == {'passed': 413, 'skipped': 3}
    for entry in baseline['test_inventory']['files']:
        name = entry['path']
        assert before['files'][name] == upgraded['files'][name] == entry['sha256']
    patch = (ROOT / 'upgrade.diff').read_text()
    paths = [line for line in patch.splitlines() if line.startswith('diff --git ')]
    assert paths == [f'diff --git a/{name} b/{name}' for name in changed]


def verify_environment_and_scan():
    before, after = load('environment-baseline.json'), load('environment-upgraded.json')
    assert before['python'] == after['python'] == '3.10.19'
    changes = {name: [before['packages'].get(name), after['packages'].get(name)]
               for name in sorted(before['packages'] | after['packages'])
               if before['packages'].get(name) != after['packages'].get(name)}
    assert changes == {'pathspec': ['0.12.1', '1.1.1']}
    assert before['packages']['pytest'] == '8.4.2'
    assert before['packages']['pyyaml'] == '6.0.3'
    plan = load('plan.json')
    assert plan['schema'] == 'upgrade-anything/plan@1' and len(plan['rungs']) == 1
    rung = plan['rungs'][0]
    assert (rung['id'], rung['from'], rung['to']) == ('pathspec@1', '0.12.1', '1.1.1')
    scan = load('scan.json')
    assert scan['schema'] == 'upgrade-anything/scan@1'
    assert scan['detected_version'] == scan['target_version'] == '1.1.1'
    assert scan['coverage'] == {'parse_errors': 0, 'resolved': 12, 'unresolved': 0, 'uses': 12}
    assert len(scan['uses']) == 12 and scan['at_risk'] == scan['parse_errors'] == []


def verify_gate(gate):
    assert gate['schema'] == 'upgrade-anything/gate@1' and gate['verdict'] == 'verified'
    tests = gate['tests']
    assert tests['status'] == 'passed'
    assert tests['baseline_exit_code'] == tests['current_exit_code'] == 0
    assert tests['baseline_test_count'] == tests['current_test_count'] == 416
    assert tests['changed_tests'] == tests['errors'] == []
    assert gate['anti_cheat']['status'] == 'clean'
    assert gate['anti_cheat']['findings'] == gate['anti_cheat']['errors'] == []
    oracle = gate['oracle']
    assert oracle['status'] == 'clean' and not oracle['drifted']
    assert oracle['errors'] == [] and len(oracle['targets']) == 2
    for index, target in enumerate(oracle['targets'], 1):
        assert target == {'id': f'cli-{index:03}', 'passed': 1, 'total': 1, 'failing_cases': []}
    advisory = gate['advisory']['redhanded']
    assert advisory['status'] == 'clean' and advisory['finding_count'] == 0
    assert advisory['findings'] == advisory['errors'] == [] and advisory['exit_code'] == 0


def verify_behavior_and_workflow():
    for name in ['control-gate.json', 'final-gate.json']:
        verify_gate(load(name))
    run = load('run.json')
    assert run['schema'] == 'upgrade-anything/run@1' and run['state'] == 'verified'
    assert run['base_head'] == BASE and run['rounds_started'] == 1
    assert run['branch'] == 'upgrade-anything/pathspec@1'
    verify_gate(run['evaluations'][-1]['report'])
    status = load('status.json')
    assert status['rungs'][0]['state'] == 'verified'
    targets = load('baseline.json')['oracle']['targets']
    assert [target['command'] for target in targets] == [
        '.venv/bin/yamllint --version', '.venv/bin/yamllint --help']
    for index, target in enumerate(targets, 1):
        assert target['id'] == f'cli-{index:03}' and target['cases'] == 1
        directory = ROOT / 'recordings' / target['id']
        assert 'status.code = 0' in (directory / 'exact-command.toml').read_text()
        assert (directory / 'exact-command.stderr').read_bytes() == b''
        output = (directory / 'exact-command.stdout').read_text()
        if index == 1:
            assert output == 'yamllint 1.36.0\n'
        else:
            assert 'usage: yamllint' in output
    commands = load('commands.json')['commands']
    for name in ['baseline-tests', 'freeze', 'scan', 'control-gate', 'go-resume-with-uv',
                 'postcommit-gate', 'status', 'report-md', 'report-html']:
        assert commands[name]['exit'] == 0, name
    assert commands['go-resume']['exit'] == 1
    assert 'No module named venv' in (ROOT / 'go-resume.stdout').read_text()


def verify_previous_attempts():
    initial = load('initial-invalid/run.json')['evaluations'][-1]['report']
    assert initial['tests']['status'] == 'passed' and initial['verdict'] == 'regression'
    assert initial['oracle']['status'] == 'drifted'
    assert [target['passed'] for target in initial['oracle']['targets']] == [1, 0, 0]
    old = (ROOT / 'initial-unmatched/baseline-packages.txt').read_text()
    new = (ROOT / 'initial-unmatched/upgraded-packages.txt').read_text()
    assert 'PyYAML==6.0.3\n' in old and 'PyYAML==6.0.4\n' in new
    assert 'flake8==7.5.0\n' in new and 'flake8==' not in old


def verify_local_repository(repo):
    def git(*arguments):
        return subprocess.check_output(['git', *arguments], cwd=repo).decode()

    assert git('rev-parse', 'HEAD').strip() == BASE
    assert git('status', '--short', '--untracked-files=no') == ''
    assert git('rev-parse', 'upgrade-anything/pathspec@1').strip() == UPGRADED
    assert git('diff', BASE, UPGRADED) == (ROOT / 'upgrade.diff').read_text()
    snapshot = load('source-before.json')
    for name, digest in snapshot['files'].items():
        assert hashlib.sha256((repo / name).read_bytes()).hexdigest() == digest, name


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--write-checksums', action='store_true')
    parser.add_argument('--repo', type=Path)
    arguments = parser.parse_args()
    if arguments.write_checksums:
        manifest = {'schema': 'upgrade-anything/field-checksums@1', 'files': checksums()}
        (ROOT / 'checksums.json').write_text(json.dumps(manifest, indent=2, sort_keys=True) + '\n')
    manifest = load('checksums.json')
    assert manifest['schema'] == 'upgrade-anything/field-checksums@1'
    assert manifest['files'] == checksums(), 'Evidence file set or contents changed'
    verify_sources()
    verify_environment_and_scan()
    verify_behavior_and_workflow()
    verify_previous_attempts()
    if arguments.repo is not None:
        verify_local_repository(arguments.repo.resolve())
    print('yamllint evidence verified: 413 passed/3 skipped, matched environments, '
          '12 resolved uses and two clean CLI cases; earlier attempts retained')
