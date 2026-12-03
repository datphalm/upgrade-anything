"""Check the saved Boxen field evidence offline, without Node or provider access."""

import hashlib
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parent


def read(name):
    return json.loads((ROOT / name).read_text())


def checksums():
    manifest = read('checksums.json')
    assert manifest['schema'] == 'upgrade-anything/field-checksums@1'
    files = {str(path.relative_to(ROOT)) for path in ROOT.rglob('*')
             if path.is_file() and path.name != 'checksums.json'}
    assert files == set(manifest['files'])
    for name, digest in sorted(manifest['files'].items()):
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest, name


def sources():
    metadata = read('metadata.json')
    before, after = read('source-before.json'), read('source-after.json')
    assert before == after
    assert before['head'] == metadata['original_commit'] == 'bbebe45d9aa8f2fd63448150b1ce804ce926e5a6'
    assert metadata['original_tracked_status'] == ''
    upgraded = read('source-upgraded.json')
    assert upgraded['head'] == metadata['upgrade_head']
    assert upgraded['head'].startswith('bc209c5')
    assert set(before['files']) == set(upgraded['files'])
    assert [name for name in before['files'] if before['files'][name] != upgraded['files'][name]] == ['package.json']
    assert metadata['changed_files'] == ['package.json']
    assert metadata['original_tests_and_snapshots_unchanged']
    baseline = read('baseline.json')
    assert baseline['schema'] == 'upgrade-anything/baseline@1'
    assert baseline['test']['command'] == 'npm test' and baseline['test']['exit_code'] == 0
    inventory = baseline['test_inventory']['files']
    assert len(inventory) == 33
    assert sum(file['test_functions'] for file in inventory) == 84
    assert sum(file['assertions'] for file in inventory) == 95
    assert sum(file['language'] == 'snapshot' for file in inventory) == 22
    assert all(file['sha256'] == before['files'][file['path']] for file in inventory)
    rung, = read('plan.json')['rungs']
    assert (rung['id'], rung['from'], rung['to']) == ('string-width@6', '5.1.2', '6.1.0')
    scan = read('scan-after.json')
    assert scan['detected_version'] == '6.1.0'
    assert scan['coverage'] == {'uses': 1, 'resolved': 1, 'unresolved': 0, 'parse_errors': 0}
    assert scan['at_risk'] == scan['parse_errors'] == []


def environment():
    before, after = read('environment-baseline.json'), read('environment-upgraded.json')
    metadata = read('metadata.json')
    assert before['node'] == after['node'] == metadata['runtime'] == 'v22.23.5'
    assert before['npm'] == after['npm'] == metadata['npm'] == '10.9.9'
    old, new = before['installed'], after['installed']
    changes = {name: {'before': old.get(name), 'after': new.get(name)}
               for name in sorted(set(old) | set(new)) if old.get(name) != new.get(name)}
    assert changes == metadata['environment_changes']
    assert old['string-width']['version'] == '5.1.2' and new['string-width']['version'] == '6.1.0'
    for change in changes.values():
        assert change['after']['name'] in {'string-width', 'emoji-regex'}
        if change['before'] is not None:
            assert change['before']['name'] in {'string-width', 'emoji-regex'}
    by_name = lambda packages: {(package['name'], package['version']) for package in packages.values()
                                if package['name'] not in {'string-width', 'emoji-regex'}}
    assert by_name(old) == by_name(new)


def behavior():
    before, after = read('behavior-baseline.json')['cases'], read('behavior-upgraded.json')['cases']
    assert before == after and len(before) == 6
    for index, case in enumerate(before, 1):
        assert case['exit'] == 0 and case['stderr'] == ''
        output = json.loads(case['stdout'])
        assert output['schema'] == 'upgrade-anything/boxen-behavior@1'
        assert output['case'] == case['case'] and output['output']
        folder = ROOT / f'recordings/cli-{index:03}'
        assert (folder / 'exact-command.stdout').read_text() == case['stdout']
        assert (folder / 'exact-command.stderr').read_bytes() == b''
        assert 'status.code = 0' in (folder / 'exact-command.toml').read_text()


def gates():
    for name in ['control-gate.json', 'gate.json']:
        gate = read(name)
        assert gate['schema'] == 'upgrade-anything/gate@1' and gate['verdict'] == 'verified'
        tests = gate['tests']
        assert tests['status'] == 'passed'
        assert tests['baseline_exit_code'] == tests['current_exit_code'] == 0
        assert tests['baseline_test_count'] == tests['current_test_count'] == 84
        assert tests['changed_tests'] == tests['errors'] == []
        assert gate['anti_cheat']['findings'] == gate['anti_cheat']['errors'] == []
        assert gate['oracle']['status'] == 'clean' and gate['oracle']['errors'] == []
        assert len(gate['oracle']['targets']) == 6
        assert all(target['passed'] == target['total'] == 1 for target in gate['oracle']['targets'])
    run = read('run.json')
    assert run['state'] == 'verified' and run['rounds_started'] == 0
    assert run['evaluations'][0]['report']['tests']['current_test_count'] == 84
    assert read('before-ava-fix/gate.stdout')['tests']['current_test_count'] is None
    assert all(file['assertions'] == 0 for file in
               read('before-ava-inventory-fix/baseline.json')['test_inventory']['files'])
    assert '4 failed' in (ROOT / 'ava-before-fix.txt').read_text()
    assert '4 failed' in (ROOT / 'assertions-before-fix.txt').read_text()
    assert all(command['exit'] == 0 for command in read('commands.json')['commands'].values())


if __name__ == '__main__':
    checksums()
    sources()
    environment()
    behavior()
    gates()
    print('Boxen evidence verified: 84 unchanged tests, 95 assertions, 22 snapshots, six exact cases; verified without an agent repair.')
