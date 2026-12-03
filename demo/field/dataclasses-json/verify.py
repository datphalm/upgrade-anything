"""Verify the saved dataclasses-json field evidence without network access."""

import hashlib
import json
from pathlib import Path
import re
import xml.etree.ElementTree as ET


ROOT = Path(__file__).resolve().parent


def read(name):
    return json.loads((ROOT / name).read_text())


def checksums():
    manifest = read('checksums.json')
    assert manifest['schema'] == 'upgrade-anything/field-checksums@1'
    actual = {str(path.relative_to(ROOT)) for path in ROOT.rglob('*')
              if path.is_file() and path.name != 'checksums.json'}
    assert actual == set(manifest['files'])
    for name, digest in sorted(manifest['files'].items()):
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest, name


def sources():
    before, after, upgraded = (read(name) for name in
                              ['source-before.json', 'source-after.json', 'source-upgraded.json'])
    assert before['head'] == after['head'] == '5207d26051c1f387892e1559ef5fa44ef7e611d7'
    assert before['tracked'] == after['tracked']
    metadata = read('metadata.json')
    changed = sorted(name for name in set(before['tracked']) | set(upgraded['tracked'])
                     if before['tracked'].get(name) != upgraded['tracked'].get(name))
    assert changed == metadata['changed_files']
    assert changed == ['dataclasses_json/api.py', 'dataclasses_json/mm.py', 'pyproject.toml']
    assert before['head'] != upgraded['head'] == 'a3cc4c566eff099e9f016fe0fe2389133c9b13a6'
    assert metadata['original_tracked_status'] == metadata['upgraded_tracked_status'] == ''
    assert metadata['all_original_tests_unchanged']
    assert all(upgraded['tracked'].get(name) == digest for name, digest in before['tracked'].items()
               if name.startswith('tests/'))
    baseline = read('baseline.json')
    assert baseline['schema'] == 'upgrade-anything/baseline@1'
    assert baseline['test']['command'] == '.venv/bin/python -m pytest -q'
    assert baseline['test']['exit_code'] == 0
    for file in baseline['test_inventory']['files']:
        assert file['sha256'] == before['tracked'][file['path']], file['path']
    junit = ET.parse(ROOT / 'baseline-junit.xml').getroot()
    assert sum(int(suite.get('tests', 0)) for suite in junit.iter('testsuite')) == 301
    assert sum(int(suite.get('failures', 0)) for suite in junit.iter('testsuite')) == 0
    assert sum(int(suite.get('errors', 0)) for suite in junit.iter('testsuite')) == 0
    assert sum(int(suite.get('skipped', 0)) for suite in junit.iter('testsuite')) == 3
    rung, = read('plan.json')['rungs']
    assert (rung['id'], rung['from'], rung['to']) == ('marshmallow@4', '3.26.2', '4.0.1')


def environments():
    before, after = read('environment-baseline.json'), read('environment-upgraded.json')
    assert before['python'] == after['python'] == '3.10.19'
    assert before['packages']['marshmallow'] == '3.26.2'
    assert after['packages']['marshmallow'] == '4.0.1'
    assert {name: version for name, version in before['packages'].items() if name != 'marshmallow'} == {
        name: version for name, version in after['packages'].items() if name != 'marshmallow'}
    pins = dict(line.split('==') for line in (ROOT / 'support-requirements.txt').read_text().splitlines())
    assert all(before['packages'][name] == version for name, version in pins.items())


def behavior():
    before, after = read('behavior-baseline.json')['cases'], read('behavior-upgraded.json')['cases']
    assert before == after and len(before) == 3
    for index, case in enumerate(before, 1):
        assert case['exit'] == 0 and case['stdout'] and not case['stderr']
        folder = ROOT / f'recordings/cli-{index:03}'
        assert (folder / 'exact-command.stdout').read_text() == case['stdout']
        assert (folder / 'exact-command.stderr').read_text() == case['stderr']
        assert 'status.code = 0' in (folder / 'exact-command.toml').read_text()
    assert read('calls/metadata.json')['recorded'] == 88
    assert len((ROOT / 'calls/calls.jsonl').read_text().splitlines()) == 88


def gates():
    control = read('control-gate.json')
    assert control['verdict'] == 'verified'
    assert control['tests']['baseline_test_count'] == control['tests']['current_test_count'] == 301
    assert control['calls']['status'] == 'clean' and control['calls']['replayed'] == 88
    for name in ['control-gate.json', 'before-resume-gate.json', 'gate.json']:
        gate = read(name)
        assert gate['schema'] == 'upgrade-anything/gate@1' and gate['verdict'] == 'verified'
        assert gate['tests']['status'] == 'passed'
        assert gate['tests']['baseline_test_count'] == gate['tests']['current_test_count'] == 301
        assert gate['tests']['changed_tests'] == gate['tests']['errors'] == []
        assert any('298 passed, 3 skipped' in line for line in gate['tests']['output_tail'])
        assert gate['anti_cheat']['findings'] == gate['anti_cheat']['errors'] == []
        assert gate['oracle']['status'] == 'clean' and not gate['oracle']['errors']
        assert len(gate['oracle']['targets']) == 3
        assert all(target['passed'] == target['total'] == 1 for target in gate['oracle']['targets'])
        assert gate['calls']['status'] == 'clean'
        assert gate['calls']['recorded'] == gate['calls']['replayed'] == 88
        assert not gate['calls']['errors'] and not gate['calls']['failing_calls']
    assert read('before-resume-run.json')['state'] == 'failed:unverified'
    assert read('run.json')['state'] == 'verified'
    assert read('agent-exit.json')['exit'] == 124
    assert 'exit status: 124' in (ROOT / 'go.stderr').read_text()
    assert 'verdict: verified' in (ROOT / 'go-resume.txt').read_text()
    scan = read('scan.json')
    assert scan['detected_version'] == '4.0.1'
    assert scan['coverage'] == {'uses': 16, 'resolved': 16, 'unresolved': 0, 'parse_errors': 0}
    commands = read('commands.json')['commands']
    for name in ['cargo-fmt', 'cargo-fmt-check', 'cargo-clippy', 'cargo-test']:
        assert commands[name]['exit'] == 0, name
    assert commands['go']['exit'] == 1
    assert commands['go-resume']['exit'] == commands['gate']['exit'] == 0
    results = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',
                         (ROOT / 'cargo-test.txt').read_text())
    assert sum(int(passed) for passed, _ in results) == 336
    assert sum(int(ignored) for _, ignored in results) == 1


if __name__ == '__main__':
    checksums()
    sources()
    environments()
    behavior()
    gates()
    print('dataclasses-json evidence verified: 298 passed, three existing skips, three exact clients and 88 calls; matching support packages and a clean postcommit gate.')
