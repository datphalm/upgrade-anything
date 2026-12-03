use std::fs;

use crate::ecosystem::{detect, legacy};

#[test]
fn detects_setup_py_literals_without_executing_project_code() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(repo.path().join("setup.py"), "from setuptools import setup\nraise RuntimeError('must never execute')\nrequirements = ['SQLAlchemy>=1.4,<2', 'requests[socks]>=2; python_version >= \"3.8\"']\nsetup(name='sample', install_requires=requirements, python_requires='>=3.8')\n").unwrap();
    let inventory = detect(repo.path()).unwrap();
    let python = &inventory.ecosystems[0];
    assert_eq!(python.packages.len(), 2);
    assert_eq!(python.packages[0].name, "SQLAlchemy");
    assert_eq!(python.packages[0].spec, ">=1.4,<2");
    assert_eq!(python.packages[0].manifest.to_str(), Some("setup.py"));
    assert_eq!(python.runtime.as_ref().unwrap().spec, ">=3.8");
    legacy::bump(&repo.path().join("setup.py"), Some("sqlalchemy"), "2.0.58").unwrap();
    assert_eq!(
        detect(repo.path()).unwrap().ecosystems[0].packages[0].spec,
        "==2.0.58"
    );
    assert!(!repo.path().join("executed").exists());
}

#[test]
fn legacy_bumps_preserve_comments_extras_markers_unicode_and_test_configuration() {
    for (filename, content, before, after) in [
        (
            "setup.py",
            "# café\nfrom setuptools import setup\nsetup(install_requires=[\"SQLAlchemy[asyncio]>=1.4; python_version >= '3.8'\", 'other>=1'], python_requires='>=3.8') # keep\n",
            "SQLAlchemy[asyncio]>=1.4; python_version >= '3.8'",
            "SQLAlchemy[asyncio]==2.0.58; python_version >= '3.8'",
        ),
        (
            "setup.cfg",
            "# café\n[metadata]\nname = sample\n[options]\ninstall_requires =\n    SQLAlchemy[asyncio]>=1.4; python_version >= '3.8' # keep\n    other>=1\npython_requires = >=3.8\n[tool:pytest]\naddopts = -q\n",
            "SQLAlchemy[asyncio]>=1.4; python_version >= '3.8'",
            "SQLAlchemy[asyncio]==2.0.58; python_version >= '3.8'",
        ),
    ] {
        let repo = tempfile::tempdir().unwrap();
        let path = repo.path().join(filename);
        fs::write(&path, content).unwrap();
        legacy::bump(&path, Some("sqlalchemy"), "2.0.58").unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            content.replace(before, after)
        );
        legacy::bump(&path, None, "3.10.19").unwrap();
        assert_eq!(
            detect(repo.path()).unwrap().ecosystems[0]
                .runtime
                .as_ref()
                .unwrap()
                .spec,
            "==3.10.19"
        );
    }
}

#[test]
fn setup_cfg_is_detected_with_a_build_only_pyproject() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("pyproject.toml"),
        "[build-system]\nrequires = ['setuptools']\nbuild-backend = 'setuptools.build_meta'\n",
    )
    .unwrap();
    fs::write(repo.path().join("setup.cfg"), "[metadata]\nname = sample\n[options]\ninstall_requires = SQLAlchemy>=1.4,<2\npython_requires = >=3.8\n").unwrap();
    let inventory = detect(repo.path()).unwrap();
    assert_eq!(inventory.ecosystems.len(), 1);
    assert_eq!(inventory.ecosystems[0].packages[0].spec, ">=1.4,<2");
    assert_eq!(
        inventory.ecosystems[0].packages[0].manifest.to_str(),
        Some("setup.cfg")
    );
}

#[test]
fn unresolved_setup_metadata_is_an_explicit_error() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("setup.py"),
        "from setuptools import setup\nsetup(install_requires=calculate_requirements())\n",
    )
    .unwrap();
    let error = detect(repo.path()).unwrap_err();
    assert!(format!("{error:#}").contains("metadata is dynamic"));
}

#[test]
fn unrelated_requirements_do_not_hide_dynamic_setup_metadata() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("setup.py"),
        "from setuptools import setup\nsetup(install_requires=calculate_requirements())\n",
    )
    .unwrap();
    fs::write(repo.path().join("requirements.txt"), "pytest>=7\n").unwrap();

    let error = detect(repo.path()).unwrap_err();

    assert!(format!("{error:#}").contains("metadata is dynamic"));
}

#[test]
fn legacy_manifest_bumps_preserve_crlf_source_offsets() {
    for (filename, source) in [
        (
            "setup.py",
            "# café\nfrom setuptools import setup\nsetup(install_requires=['SQLAlchemy>=1.4', 'other>=1'])\n",
        ),
        (
            "setup.cfg",
            "# café\n[metadata]\nname = sample\n[options]\ninstall_requires =\n    SQLAlchemy>=1.4\n    other>=1\n",
        ),
    ] {
        let repo = tempfile::tempdir().unwrap();
        let path = repo.path().join(filename);
        let content = source.replace('\n', "\r\n");
        fs::write(&path, &content).unwrap();

        legacy::bump(&path, Some("sqlalchemy"), "2.0.58").unwrap();

        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            content.replace("SQLAlchemy>=1.4", "SQLAlchemy==2.0.58")
        );
        assert_eq!(
            detect(repo.path()).unwrap().ecosystems[0].packages[0].spec,
            "==2.0.58"
        );
    }
}

#[test]
fn legacy_projects_using_requirement_files_keep_the_actual_dependency_location() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(repo.path().join("setup.py"), "from setuptools import setup\nwith open('requirements.txt') as f:\n    requirements = f.read().splitlines()\nsetup(install_requires=requirements, python_requires='>=3.8')\n").unwrap();
    fs::write(repo.path().join("requirements.txt"), "SQLAlchemy>=1.4,<2\n").unwrap();
    let inventory = detect(repo.path()).unwrap();
    assert_eq!(inventory.ecosystems[0].packages.len(), 1);
    assert_eq!(
        inventory.ecosystems[0].packages[0].manifest.to_str(),
        Some("requirements.txt")
    );
}

#[test]
fn line_reading_requirement_files_are_recognized_like_searxng() {
    for reader in [
        "[l.strip() for l in f.readlines()]",
        "f.readlines()",
        "[line.strip() for line in f]",
        "[line for line in f.read().splitlines() if line]",
    ] {
        let repo = tempfile::tempdir().unwrap();
        fs::write(
            repo.path().join("setup.py"),
            format!("from setuptools import setup\nwith open('requirements.txt') as f:\n    requirements = {reader}\nsetup(install_requires=requirements)\n"),
        )
        .unwrap();
        fs::write(
            repo.path().join("requirements.txt"),
            "python-dateutil==2.9.0.post0\n",
        )
        .unwrap();
        let inventory = detect(repo.path()).unwrap_or_else(|error| panic!("{reader}: {error:#}"));
        let package = &inventory.ecosystems[0].packages[0];
        assert_eq!(
            package.manifest.to_str(),
            Some("requirements.txt"),
            "{reader}"
        );
        assert_eq!(package.spec, "==2.9.0.post0", "{reader}");
    }
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("setup.py"),
        "from setuptools import setup\nwith open('requirements.txt') as f:\n    requirements = [l.upper() for l in f.readlines()]\nsetup(install_requires=requirements)\n",
    )
    .unwrap();
    fs::write(repo.path().join("requirements.txt"), "six==1.16.0\n").unwrap();
    let error = detect(repo.path()).unwrap_err();
    assert!(format!("{error:#}").contains("metadata is dynamic"));
}

#[test]
fn detects_static_setup_requirement_reader_without_executing_it() {
    let repo = tempfile::tempdir().unwrap();
    fs::write(
        repo.path().join("setup.py"),
        include_str!("../../../tests/fixtures/python-requirements-reader/setup.py"),
    )
    .unwrap();
    fs::write(repo.path().join("REQUIREMENTS.txt"), "SQLAlchemy>=1.4,<2\n").unwrap();

    let inventory = detect(repo.path()).unwrap();

    assert_eq!(inventory.ecosystems[0].packages.len(), 1);
    let package = &inventory.ecosystems[0].packages[0];
    assert_eq!(package.name, "SQLAlchemy");
    assert_eq!(package.spec, ">=1.4,<2");
    assert_eq!(package.manifest.to_str(), Some("REQUIREMENTS.txt"));
    assert_eq!(
        inventory.ecosystems[0].runtime.as_ref().unwrap().spec,
        ">=3.9"
    );
}

#[test]
fn setup_requirement_reader_rejects_filtered_or_transformed_dependencies() {
    let source = include_str!("../../../tests/fixtures/python-requirements-reader/setup.py");
    for (before, after) in [
        ("return reqs", "return []"),
        ("startswith(\"#\")", "startswith(\"SQLAlchemy\")"),
        ("[line for line", "[line.lower() for line"),
        ("open(file_name, 'r')", "open('other.txt', 'r')"),
        (
            "_get_requirements(\"REQUIREMENTS.txt\")",
            "_get_requirements(\"../REQUIREMENTS.txt\")",
        ),
    ] {
        let repo = tempfile::tempdir().unwrap();
        fs::write(repo.path().join("setup.py"), source.replace(before, after)).unwrap();
        fs::write(repo.path().join("REQUIREMENTS.txt"), "SQLAlchemy>=1.4,<2\n").unwrap();

        let error = detect(repo.path()).unwrap_err();

        assert!(
            format!("{error:#}").contains("metadata is dynamic"),
            "{after}: {error:#}"
        );
    }
}
