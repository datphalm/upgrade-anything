"""Verify the saved type-is upgrade evidence without network or Node."""

import hashlib
import json
from pathlib import Path


ROOT = Path(__file__).resolve().parent


def read(name):
    return json.loads((ROOT / name).read_text())


def verify_checksums():
    manifest = read('checksums.json')
    assert manifest['schema'] == 'upgrade-anything/field-checksums@1'
    actual = {str(path.relative_to(ROOT)) for path in ROOT.rglob('*')
              if path.is_file() and path.name != 'checksums.json'}
    assert actual == set(manifest['files']), 'Evidence file set changed'
    for name, digest in sorted(manifest['files'].items()):
        assert hashlib.sha256((ROOT / name).read_bytes()).hexdigest() == digest, name


def verify_sources():
    metadata = read('metadata.json')
    assert metadata['original_commit'] == 'bfebe3d4ac312debccb7dbbc79242e2581dea5f0'
    assert metadata['original_head_unchanged'] and metadata['original_tracked_files_unchanged']
    assert metadata['original_tracked_status'] == ''
    assert read('source-before.json') == read('source-after.json')
    plan = read('plan.json')
    assert plan['schema'] == 'upgrade-anything/plan@1' and len(plan['rungs']) == 1
    rung = plan['rungs'][0]
    assert (rung['id'], rung['from'], rung['to']) == ('mime-types@3', '2.1.35', '3.0.2')
    baseline = read('baseline.json')
    assert baseline['test']['command'] == 'npm test' and baseline['test']['exit_code'] == 0
    inventory = baseline['test_inventory']['files']
    assert len(inventory) == 1
    assert inventory[0]['test_functions'] == 38 and inventory[0]['assertions'] == 110
    assert metadata['original_subject_tests_unchanged']
    assert metadata['changed_files'] == ['README.md', 'index.js', 'package.json', 'test/mime-types.js']
    assert metadata['added_files'] == ['test/mime-types.js']
    added = (ROOT / 'added-tests/mime-types.js').read_text()
    assert added.count("  it('") == 8
    patch = (ROOT / 'upgrade.diff').read_text()
    assert 'diff --git a/test/test.js b/test/test.js' not in patch
    section = patch.split('diff --git a/test/mime-types.js b/test/mime-types.js\n')[1]
    assert 'new file mode 100644' in section
    assert ''.join(line[1:] + '\n' for line in section.splitlines()
                   if line.startswith('+') and not line.startswith('+++')) == added
    before, after = read('environment-baseline.json'), read('environment-upgraded.json')
    assert before['node'] == after['node'] == metadata['runtime']
    assert before['npm'] == after['npm'] == metadata['npm']
    differences = {name: {'before': before['installed'].get(name), 'after': after['installed'].get(name)}
                   for name in sorted(set(before['installed']) | set(after['installed']))
                   if before['installed'].get(name) != after['installed'].get(name)}
    assert differences == metadata['environment_changes']
    assert differences['mime-types']['before']['version'] == '2.1.35'
    assert differences['mime-types']['after']['version'] == '3.0.2'
    assert all(value['before']['name'] in {'mime-types', 'mime-db'} for value in differences.values())


def verify_behavior():
    metadata = read('metadata.json')
    before, after = read('behavior-baseline.json')['cases'], read('behavior-upgraded.json')['cases']
    targets = read('gate.json')['oracle']['targets']
    assert len(before) == len(after) == len(targets) == 6
    matches = {}
    for index, (old, new, target) in enumerate(zip(before, after, targets, strict=True), 1):
        assert old['case'] == new['case']
        assert old['exit'] == new['exit'] == 0 and old['stderr'] == new['stderr'] == ''
        assert json.loads(old['stdout'])['schema'] == 'upgrade-anything/type-is-behavior@1'
        matches[old['case']] = old == new
        assert target['id'] == f'cli-{index:03}' and target['total'] == 1
        assert target['passed'] == int(old == new)
        recorded = ROOT / f'recordings/cli-{index:03}'
        assert (recorded / 'exact-command.stdout').read_text() == old['stdout']
        assert (recorded / 'exact-command.stderr').read_text() == ''
        assert 'status.code = 0' in (recorded / 'exact-command.toml').read_text()
    assert matches == metadata['behavior_matches']
    control = read('control-gate.json')
    assert control['verdict'] == 'verified' and control['oracle']['status'] == 'clean'
    assert all(target['passed'] == target['total'] == 1 for target in control['oracle']['targets'])


def verify_invalid_first_recording():
    metadata = read('metadata.json')
    assert len(metadata['invalid_initial_commit']) == 40
    assert metadata['invalid_initial_commit'].startswith('d62f0b9')
    assert metadata['invalid_initial_commit'] != metadata['original_commit']
    assert 'mime-types' in (ROOT / 'initial-empty-cwd/upgrade.diff').read_text()
    initial = read('initial-empty-cwd/gate.json')
    assert initial['verdict'] == 'verified' and initial['oracle']['status'] == 'clean'
    for index in range(1, 7):
        folder = ROOT / f'initial-empty-cwd/recordings/cli-{index:03}'
        assert (folder / 'exact-command.stdout').read_bytes() == b''
        assert 'MODULE_NOT_FOUND' in (folder / 'exact-command.stderr').read_text()
        assert 'status.code = 1' in (folder / 'exact-command.toml').read_text()
    assert 'left: None' in (ROOT / 'mocha-before-fix.txt').read_text()
    assert '0 passed; 2 failed' in (ROOT / 'cwd-before-fix.txt').read_text()


def verify_gate_and_workflow():
    metadata = read('metadata.json')
    gate = read('gate.json')
    assert gate['schema'] == 'upgrade-anything/gate@1' and gate['verdict'] == metadata['gate_verdict']
    assert gate['tests']['status'] == 'passed'
    assert gate['tests']['baseline_test_count'] == metadata['baseline_test_count'] == 38
    assert gate['tests']['current_test_count'] == metadata['upgraded_test_count'] == 46
    assert gate['tests']['baseline_exit_code'] == gate['tests']['current_exit_code'] == 0
    assert gate['tests']['changed_tests'] == gate['tests']['errors'] == []
    assert gate['anti_cheat']['status'] == 'clean'
    assert gate['anti_cheat']['findings'] == gate['anti_cheat']['errors'] == []
    assert gate['oracle']['errors'] == [] and gate['calls'] is None
    assert read('run.json')['state'] == metadata['go_state']
    assert metadata['go_state'] == 'failed:unverified' and metadata['upgrade_commit'] is None
    assert metadata['tool_rounds_started'] == 0 and metadata['actual_agent_attempts'] == 1
    assert metadata['agent_deadline_seconds'] == 300 and metadata['wrapper_setup_failures'] == 1
    commands = read('commands.json')['commands']
    for name in ['baseline-test', 'baseline-lint', 'plan', 'scan-before', 'freeze-corrected',
                 'control-gate-corrected', 'scan-after', 'status', 'report', 'report-html', 'upgraded-lint']:
        assert commands[name]['exit'] == 0, name
    assert commands['gate']['exit'] == (0 if gate['verdict'] == 'verified' else 1)
    assert commands['go']['exit'] == commands['go-resume']['exit'] == 1
    assert 'exit status: 124' in (ROOT / 'go.txt').read_text()


if __name__ == '__main__':
    verify_checksums()
    verify_sources()
    verify_behavior()
    verify_invalid_first_recording()
    verify_gate_and_workflow()
    print('type-is evidence verified: 38 preserved tests plus 8 additions, six exact behavior cases, invalid first recording retained; go timed out and standalone gate verified.')
