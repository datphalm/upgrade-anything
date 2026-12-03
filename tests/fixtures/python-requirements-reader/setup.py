from setuptools import setup


def _get_requirements(file_name):
    with open(file_name, 'r') as f:
        reqs = [line for line in f if not line.startswith("#")]
    return reqs


raise RuntimeError("static inspection must never execute setup.py")
setup(install_requires=_get_requirements("REQUIREMENTS.txt"), python_requires=">=3.9")
