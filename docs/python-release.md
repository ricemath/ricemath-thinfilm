# Releasing the Python package pyrmaththinfilm

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v*` is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## Trusted publisher (once, before the first release)

On PyPI, add a trusted publisher to the project with these fields:

| Field | Value |
|---|---|
| PyPI project | `pyrmaththinfilm` |
| Owner | `ricemath` |
| Repository | `ricemath-thinfilm` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

## Release steps

1. Set `version` in `python/pyproject.toml` to the new version (for example `0.1.0`).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch (for example `py-v0.1.0`).
4. The workflow builds the wheels, checks that the version of `python/pyproject.toml` equals the tag
   without `py-v`, checks that every file in `dist` starts with `pyrmaththinfilm-`, and publishes the
   wheels with `pypa/gh-action-pypi-publish`.

A tag `v*` (for example the Rust tag `v0.1.0`) does not start this workflow.
