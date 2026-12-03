"""Verify the saved Click runtime field evidence offline."""

import hashlib
import json
from pathlib import Path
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
    metadata = read('metadata.json')
    before, after = read('source-before.json'), read('source-after.json')
    assert before == after
    assert before['head'] == metadata['original_commit'] == '874ca2bc1c30d93a4ac6e36a15ed685eafe89097'
    upgraded = read('source-upgraded.json')
    assert upgraded['head'] == metadata['upgrade_commit'] != before['head']
    assert set(upgraded['tracked']) == set(before['tracked'])
    assert [name for name in before['tracked']
            if before['tracked'][name] != upgraded['tracked'][name]] == ['setup.cfg']
    assert metadata['changed_files'] == ['setup.cfg']
    assert metadata['original_tracked_status'] == metadata['upgraded_tracked_status'] == ''
    assert metadata['all_original_tests_unchanged']
    baseline = read('baseline.json')
    assert baseline['schema'] == 'upgrade-anything/baseline@1'
    assert baseline['test']['command'] == '.venv/bin/python -m pytest -q'
    assert baseline['test']['exit_code'] == 0
    for file in baseline['test_inventory']['files']:
        assert file['sha256'] == before['tracked'][file['path']], file['path']
    junit = ET.parse(ROOT / 'baseline-junit.xml').getroot()
    assert sum(int(suite.get('tests', 0)) for suite in junit.iter('testsuite')) == 611
    assert sum(int(suite.get('failures', 0)) for suite in junit.iter('testsuite')) == 0
    rung, = [r for r in read('plan.json')['rungs'] if r['id'] == 'python@3.10']
    assert (rung['from'], rung['to']) == ('3.9.25', '3.10.19')
    assert metadata['plan_inferred_from'] == rung['from']


def environments():
    before, after = read('environment-baseline.json'), read('environment-upgraded.json')
    assert (before['python'], after['python']) == ('3.9.19', '3.10.19')
    assert before['packages'] == after['packages']
    assert before['packages']['click'] == '8.1.7'
    pins = dict(line.split('==') for line in
                (ROOT / 'support-requirements.txt').read_text().splitlines())
    assert before['packages'] == {'click': '8.1.7', **pins}


def behavior():
    before = read('behavior-baseline.json')['cases']
    after = read('behavior-upgraded.json')['cases']
    assert before == after and len(before) == 7
    assert [case['exit'] for case in before] == [0, 0, 0, 0, 0, 0, 2]
    for index, case in enumerate(before, 1):
        folder = ROOT / f'recordings/cli-{index:03}'
        assert (folder / 'exact-command.stdout').read_text() == case['stdout']
        assert (folder / 'exact-command.stderr').read_text() == case['stderr']
        assert f'status.code = {case["exit"]}' in (folder / 'exact-command.toml').read_text()
        assert case['stdout'] or case['stderr']


def gates():
    for name in ['control-gate.json', 'provisioned-gate.json', 'gate.json']:
        gate = read(name)
        assert gate['schema'] == 'upgrade-anything/gate@1'
        assert gate['verdict'] == 'verified'
        tests = gate['tests']
        assert tests['status'] == 'passed'
        assert tests['baseline_test_count'] == tests['current_test_count'] == 611
        assert tests['changed_tests'] == tests['errors'] == []
        assert any('589 passed, 21 skipped, 1 xfailed' in line for line in tests['output_tail'])
        assert gate['anti_cheat']['findings'] == gate['anti_cheat']['errors'] == []
        assert gate['oracle']['status'] == 'clean' and gate['oracle']['errors'] == []
        assert len(gate['oracle']['targets']) == 7
        assert all(t['passed'] == t['total'] == 1 for t in gate['oracle']['targets'])
    run = read('run.json')
    assert run['state'] == 'verified' and run['rounds_started'] == 0
    assert [e['report']['verdict'] for e in run['evaluations']] == [
        'unverified', 'unverified', 'verified']
    assert 'test runner module `pytest` was unavailable' in (ROOT / 'before-fix-resume.txt').read_text()
    assert '2 failed' in (ROOT / 'before-fix-regressions.txt').read_text()
    commands = read('commands.json')['commands']
    assert commands['before-fix-regressions']['exit'] == 101
    assert commands['go']['exit'] == commands['before-fix-go-resume']['exit'] == 1
    assert commands['scan']['exit'] == 1
    assert commands['go-resume']['exit'] == commands['gate']['exit'] == 0


if __name__ == '__main__':
    checksums()
    sources()
    environments()
    behavior()
    gates()
    print('Click evidence verified: 589 passed, 21 skipped, one expected failure; seven exact cases and matching package versions across Python 3.9.19/3.10.19.')
