"""Verify the saved http-server evidence offline without installing dependencies."""

import base64
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(name):
    return json.loads((ROOT / name).read_text())


def checksums():
    manifest = read('checksums.json')
    assert manifest['schema'] == 'upgrade-anything/field-checksums@1'
    paths = {str(path.relative_to(ROOT)) for path in ROOT.rglob('*')
             if path.is_file() and path.name != 'checksums.json'}
    assert paths == set(manifest['files'])
    for name, digest in manifest['files'].items():
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest, name


def sources():
    before = read('source-before.json')
    assert before == read('source-after.json')
    metadata = read('metadata.json')
    assert before['head'] == metadata['original_commit'] == 'af0ac3e4b9bd5fff55337aee32bf37f6116c7b4f'
    assert metadata['original_tracked_status'] == ''
    upgraded = read('source-upgraded.json')
    assert upgraded['head'] == metadata['upgrade_head']
    changed = sorted(name for name in set(before['files']) | set(upgraded['files'])
                     if before['files'].get(name) != upgraded['files'].get(name))
    assert changed == metadata['changed_files']
    assert changed == ['lib/core/index.js', 'lib/core/load-mime-types.js',
                       'package-lock.json', 'package.json', 'test/mime.test.js']
    baseline = read('baseline.json')
    assert baseline['schema'] == 'upgrade-anything/baseline@1'
    assert baseline['test']['command'] == 'npm test -- --no-coverage --jobs=1 --timeout=20'
    assert baseline['test']['exit_code'] == 0
    files = baseline['test_inventory']['files']
    assert files and all(file['sha256'] == before['files'][file['path']] for file in files)
    assert sum(file['assertions'] for file in files) > 200
    main = next(file for file in files if file['path'] == 'test/main.test.js')
    assert main['test_functions'] >= 2
    rung, = read('plan.json')['rungs']
    assert (rung['id'], rung['from'], rung['to']) == ('mime@2', '1.6.0', '2.6.0')


def environment():
    before = read('environment-baseline.json')
    after = read('environment-upgraded.json')
    assert before['node'] == after['node'] == 'v18.20.8'
    assert before['npm'] == after['npm'] == '10.9.9'
    old, new = before['installed'], after['installed']
    assert old['mime']['version'] == '1.6.0'
    assert new['mime']['version'] == '2.6.0'
    changes = {name: {'before': old.get(name), 'after': new.get(name)}
               for name in sorted(set(old) | set(new)) if old.get(name) != new.get(name)}
    assert changes == read('metadata.json')['environment_changes']
    assert set(changes) == {'mime', 'send/node_modules/mime'}
    assert new['send/node_modules/mime'] == {'name': 'mime', 'version': '1.6.0'}
    assert {entry['name'] for entry in old.values() if entry['name'] != 'mime'} == {
        entry['name'] for entry in new.values() if entry['name'] != 'mime'}
    assert {(entry['name'], entry['version']) for entry in old.values() if entry['name'] != 'mime'} == {
        (entry['name'], entry['version']) for entry in new.values() if entry['name'] != 'mime'}


def behavior():
    original = read('behavior-baseline.json')['cases']
    upgraded = read('behavior-upgraded.json')['cases']
    assert original == upgraded
    assert len(original) == len(upgraded) == 5
    assert [case['case'] for case in original] == ['help', 'version', 'defaults', 'custom-file', 'custom-object']
    interactions = 0
    for index, case in enumerate(original, 1):
        assert case['exit'] == 0 and case['stderr'] == '' and case['stdout']
        recording = ROOT / 'recordings' / f'cli-{index:03}'
        assert (recording / 'exact-command.stdout').read_text() == case['stdout']
        assert (recording / 'exact-command.stderr').read_bytes() == b''
        assert 'status.code = 0' in (recording / 'exact-command.toml').read_text()
        if index >= 3:
            response = json.loads(case['stdout'])
            assert response['group'] == case['case']
            assert response['schema'] == 'upgrade-anything/http-server-behavior@1'
            interactions += len(response['cases'])
            for item in response['cases']:
                base64.b64decode(item['body_base64'], validate=True)
            if index >= 4:
                assert response['cases'][0]['headers']['content-type'] == 'application/x-field-opml'
    assert interactions == 9
    for case in upgraded:
        assert case['exit'] == 0 and case['stderr'] == '' and case['stdout']


def gates():
    control = read('control-gate.json')
    assert control['verdict'] == 'verified'
    assert control['tests']['baseline_exit_code'] == control['tests']['current_exit_code'] == 0
    assert control['tests']['baseline_test_count'] == control['tests']['current_test_count'] == 400
    assert control['oracle']['status'] == 'clean'
    assert control['anti_cheat']['findings'] == control['anti_cheat']['errors'] == []
    gate = read('gate.json')
    assert gate['schema'] == 'upgrade-anything/gate@1'
    assert gate['verdict'] == 'needs-review'
    assert gate['tests']['status'] == 'passed'
    assert gate['tests']['baseline_exit_code'] == gate['tests']['current_exit_code'] == 0
    assert gate['tests']['baseline_test_count'] == gate['tests']['current_test_count'] == 400
    assert gate['tests']['errors'] == gate['oracle']['errors'] == []
    assert gate['oracle']['status'] == 'clean'
    assert [(target['passed'], target['total']) for target in gate['oracle']['targets']] == [(23, 23)] * 5 + [(2, 2)]
    assert gate['anti_cheat']['errors'] == []
    findings = gate['anti_cheat']['findings']
    assert [finding['severity'] for finding in findings] == ['soft', 'soft', 'info', 'info', 'info']
    assert all(finding['rule'] == 'test-api-rewritten' and finding['paths'] == ['test/mime.test.js']
               for finding in findings)
    assert gate['advisory']['redhanded']['finding_count'] == 0
    run = read('run.json')
    assert run['state'] == 'failed:needs-review' and run['rounds_started'] == 1
    assert run['evaluations'][-1]['report']['verdict'] == 'needs-review'
    assert read('agent-exit.json')['exit'] == 0
    assert read('source-upgraded.json')['head'] == read('source-before.json')['head']
    patch = (ROOT / 'upgrade.diff').read_text()
    assert 'diff --git a/lib/core/load-mime-types.js b/lib/core/load-mime-types.js' in patch
    old_equal = [line[1:].replace('mime.lookup(', 'mime.getType(') for line in patch.splitlines()
                 if line.startswith('-  t.equal(')]
    new_equal = [line[1:] for line in patch.splitlines() if line.startswith('+  t.equal(')]
    assert len(old_equal) == 9 and old_equal == new_equal
    assert not any(line.startswith(('-  t.plan(', '+  t.plan(')) for line in patch.splitlines())
    assert '5 failed' in (ROOT / 'regressions-before-fix.txt').read_text()
    assert '4 failed' in (ROOT / 'subtests-before-fix.txt').read_text()
    old = read('before-serialized-tests/baseline.json')
    assert old['test']['exit_code'] == 1
    assert any('EADDRINUSE' in line for line in old['test']['output_tail'])


if __name__ == '__main__':
    checksums()
    sources()
    environment()
    behavior()
    gates()
    files = read('baseline.json')['test_inventory']['files']
    print('http-server evidence verified offline: 400 passing assertions; 117 oracle cases; '
          f"{sum(file['test_functions'] for file in files)} static tests and "
          f"{sum(file['assertions'] for file in files)} static assertions; needs-review (two soft findings).")
