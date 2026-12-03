"""Validate the saved ufo field artifacts without network or installed packages."""

import hashlib
import json
import re
from pathlib import Path


def read(root, name):
    return json.loads((root / name).read_text())


def verify_checksums(root):
    manifest = read(root, 'checksums.json')
    assert manifest['schema'] == 'upgrade-anything/field-checksums@1'
    actual = {path.name for path in root.iterdir() if path.is_file() and path.name != 'checksums.json'}
    assert actual == set(manifest['files']), 'Evidence files were added or removed'
    for name, digest in sorted(manifest['files'].items()):
        assert hashlib.sha256((root / name).read_bytes()).hexdigest() == digest, name


def main():
    root = Path(__file__).resolve().parent
    verify_checksums(root)
    metadata = read(root, 'metadata.json')
    assert metadata['schema'] == 'upgrade-anything/field-evidence@1'
    assert metadata['baseline_tests'] == metadata['upgraded_tests'] == 473
    assert metadata['agent_rounds'] == 0
    assert metadata['direct_version_changes'] == {'vitest': ['2.0.3', '3.2.4']}
    before = read(root, 'environment-baseline.json')
    after = read(root, 'environment-upgraded.json')
    changes = {name: [version, after['packages'].get(name)] for name, version in before['packages'].items()
               if after['packages'].get(name) != version}
    assert changes == metadata['direct_version_changes']
    assert before['node'] == after['node'] == metadata['node']
    for name in ['control-gate-corrected.json', 'gate.json']:
        gate = read(root, name)
        assert gate['verdict'] == 'verified'
        assert gate['anti_cheat']['findings'] == gate['anti_cheat']['errors'] == []
        text = re.sub(r'\x1b\[[0-9;]*m', '', '\n'.join(gate['tests']['output_tail']))
        assert re.search(r'Tests\s+473 passed', text)
        assert re.search(r'Test Files\s+14 passed', text)
    assert read(root, 'scan-after.json')['coverage'] == {
        'uses': 42, 'resolved': 42, 'unresolved': 0, 'parse_errors': 0,
    }
    assert read(root, 'run.json')['state'] == 'verified'
    print('ufo evidence verified: 473 tests before/after, 42 resolved uses, no anti-cheat findings.')


if __name__ == '__main__':
    main()
