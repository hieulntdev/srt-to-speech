# AGENTS.md — SRT-to-Speech

## 1. Scope

These instructions apply to the entire SRT-to-Speech repository. All agents must follow the versioning and release rules below. Do not change existing application functionality solely to implement versioning.

## 2. Versioning standard

Use Semantic Versioning (SemVer): `MAJOR.MINOR.PATCH`.

- `MAJOR`: incompatible public API, configuration, project/data format, workflow or platform-support changes.
- `MINOR`: backward-compatible functionality or meaningful improvements.
- `PATCH`: backward-compatible bug fixes, security fixes and small improvements that do not introduce new features or change existing contracts.

Use numeric components without leading zeroes (e.g. `1.4.2`, not `1.04.02`). Stable releases must not include a pre-release suffix or build metadata.

| Change | Version increment | Example |
| --- | --- | --- |
| Breaking change | MAJOR | 1.4.2 → 2.0.0 |
| New feature, backward compatible | MINOR | 1.4.2 → 1.5.0 |
| Bug fix or compatible maintenance | PATCH | 1.4.2 → 1.4.3 |
| Multiple changes in one release | Highest applicable level | Bug fix + new feature → 1.5.0 |

Reset lower components to zero when incrementing MAJOR or MINOR.

If the repository is at a `0.x.y` version, retain the same interpretation of change types as a project convention; do not promote to stable `1.0.0` without an explicit release decision. Never reset an existing version to `1.0.0` automatically.

### SRT-to-Speech examples

- PATCH: fix invalid subtitle parsing, incorrect progress display, a UI alignment bug, or a recoverable audio-export error.
- MINOR: add a speech provider, a new export option, or an optional subtitle-processing feature without breaking existing behavior.
- MAJOR: remove an existing speech provider or supported platform, introduce incompatible subtitle/project configuration, or break existing project-file compatibility.
- Internal migration (Electron to Tauri v2): classify by the actual compatibility impact, not by the framework name. If users can continue using supported workflows and existing data without breaking changes, a MAJOR bump is not automatically required.

## 3. Pre-release versions

For builds explicitly designated as pre-release:

- `1.5.0-alpha.1`: early development.
- `1.5.0-beta.1`: testing and stabilization.
- `1.5.0-rc.1`: release candidate.
- `1.5.0`: stable release.

Increment the pre-release counter within the same stage. Restart the counter at 1 when changing stages. A stable release removes the suffix; it does not increment PATCH again.

Do not create a release version merely to generate a temporary local/test build. Use the current development version unless the user explicitly requests a pre-release.

## 4. Single source of truth and synchronization

Before modifying versions, inspect the repository to identify the active application version, build system, and all version consumers. Do not assume a file exists.

For Tauri v2, establish one authoritative application-version value. Prefer the existing canonical version in the active Tauri configuration if there is already a clear versioning convention; otherwise use the application version in the active `tauri.conf.json` (or its supported configuration equivalent).

Synchronize relevant application-owned version consumers, as applicable:

- `src-tauri/tauri.conf.json` or the active Tauri configuration.
- `src-tauri/Cargo.toml` and relevant Rust workspace package metadata when they represent the application release.
- `package.json` and applicable JavaScript package-manager lockfile root metadata when they represent the application release.
- Installer/package metadata and any platform-specific release configuration.
- About dialog or other application-version displays.
- Update manifests and release automation, if present.

Use the appropriate package manager or build tooling to regenerate affected lockfiles. Do not modify dependency versions, unrelated workspace packages, Electron leftovers, or third-party component versions merely to make them match the application version.

Prefer reading the application version at runtime or build time from official application metadata instead of hardcoding it in UI components. Keep app version, dependency version, Tauri framework version, and internal provider/API versions distinct.

If version values conflict, investigate their purpose and report the discrepancy. Do not arbitrarily overwrite the repository's version or introduce another competing version source.

## 5. Agent version-bump policy

1. For each requested change, inspect the current version and classify the change as MAJOR, MINOR, PATCH, or no release-impacting change.
2. Recommend the next version when appropriate, but do not bump the version for every edit, commit, UI adjustment, build, test, or refactor.
3. Modify the application version only when the user requests a version bump or authorizes a release that requires one.
4. When a bump is authorized, apply the highest relevant change level since the last stable release.
5. Synchronize all applicable application-version consumers in the same change set.
6. Do not invent release history, downgrade a version, reuse a published version for different contents, or rewrite existing release tags.
7. Do not publish a release, push a tag, or upload artifacts unless explicitly authorized.

Documentation-only, test-only, and internal maintenance changes normally need no immediate application-version bump. If they are deliberately included in a new compatible maintenance release, classify that release according to its actual contents.

## 6. Changelog and release conventions

Maintain the existing changelog if present; otherwise create `CHANGELOG.md` when preparing an authorized release.

Keep an `[Unreleased]` section for pending release changes, then move them into a dated release section using ISO date format `YYYY-MM-DD`. Group entries as applicable under Added, Changed, Deprecated, Removed, Fixed, and Security. Describe user-visible changes and compatibility impacts truthfully.

Use the stable Git tag convention `vMAJOR.MINOR.PATCH` (e.g. `v1.5.0`). Explicit pre-releases may use tags such as `v1.5.0-beta.1`. The application version itself must omit the `v` prefix.

Release artifacts should include the application version, platform and architecture where practical. Preserve the repository's existing artifact layout and installer naming conventions if already defined. Never put unsigned or unverified artifacts into an official release.

## 7. Release validation

Before reporting a release as ready:

- Confirm the working application version and every applicable version consumer agree with the intended release.
- Confirm the changelog and intended Git tag match the release version.
- Inspect version-bearing changes and verify unrelated application logic, settings, dependencies and user data were not modified unintentionally.
- Run the repository's available relevant tests and build commands.
- Verify the intended supported platform(s) and installer/bundle metadata. Handle pre-release suffixes according to the active packaging format's supported version rules; never silently convert a pre-release into a stable release.
- Verify the application presents the expected version, whenever runtime verification is available.
- Report any validation that could not be run; do not claim a successful release/build without evidence.

If a validation fails, stop the release process, explain the failure, and resolve it before publishing.

## 8. Required completion report

For release-impacting tasks, include:

- Previous application version.
- New version (or proposed version if no bump was authorized).
- Change classification and justification.
- Version/configuration files updated.
- Build/test results and any remaining limitations.
- Whether the release or tag was actually created/published.

For non-release tasks, state that the application version was preserved when relevant.

## 9. Source Cleanup Policy

For Clean Source, read this file, inspect the working tree, tracked and ignored
files, and record file counts and byte sizes excluding `.git/`. Verify the origin
of each cleanup target, including new artifacts. Preserve user projects, source
and Git history. Use verified project-relative paths and Windows long-path support.
Keep deletions inside the repository and avoid following links or junctions.

Complete any required build or tests before the final cleanup. Remove confirmed
generated files, check references, version metadata, secrets, Git status and
ignore rules, then report the remaining tree and size. Do not rebuild or rerun
tests after cleanup. Add newly confirmed generated paths to the registry below
and update `.gitignore` as needed. Keep local outputs out of Git.

## 10. Generated Files and Directories

The following registry applies to full Clean Source. Leading slashes refer to
the repository root. Verify generated contents before deleting, especially
when a directory or filename could contain user data.

```text
/build/llvm-test/
/build/preset-ui-*/
/build/deps/{python,python.zip,vieneu,melotts,melo.zip,nltk_data,installer.nsi}
/build/{test,release}/.work/{ui,cargo,tauri.json}
/build/release/.work/{resources,bundle.json,installer-nonsolid.nsi}
/build/test/SrtToSpeech-test-*.exe
/build/release/SrtToSpeech-release-*.exe
/build/release/srt-to-speech_*_x64-setup.exe
/build/release/{backend,runtime,tools,nltk_data}
/node_modules/
/src-tauri/gen/schemas/
/src-tauri/target/
/.venv/
/.venv-melotts/
/dist/
/.build/
/.build/{baseline,host-profile*,install-profile*,install-test*,nsis-smoke-*,smoke}
/.build/{tauri-test-data,tauri-out,tauri-resources-*,tmp*,wv-dev*,ui}
/.build/*.{zip,log,png,py,ps1,js,mjs,nsi,json}
**/__pycache__/
**/*.py[cod]
**/*.egg-info/
**/{.pytest_cache,.mypy_cache,.ruff_cache,.cache,htmlcov,coverage,tmp,temp}/
**/.coverage
/test-results/
**/*.{log,download,tmp,tsbuildinfo,swp,swo,orig,bak}
```

The legacy `.build/` tree held migration snapshots, benchmark scripts, smoke
profiles, screenshots, test audio, ZSP fixtures and downloaded packages.
Remove only confirmed generated data. Keep credentials and personal settings
out of Git. Ignore rules alone do not authorize deleting user files.

## 11. Protected Source Files

Preserve `.git/`, `.gitignore`, `AGENTS.md`, `README.md`, `DESIGN.md`, licenses
and notices, `backend_entry.py`, `srt_to_speech/`, `frontend/`, `scripts/`,
`requirements*.txt`, `package.json`, `package-lock.json`, `tsconfig.json`,
`src-tauri/{src,capabilities,icons}/`, `src-tauri/{Cargo.toml,Cargo.lock,build.rs,tauri.conf.json}`
and all required assets. Keep the maintained regression suites in `tests/`,
`frontend/tests/` and Rust source. Preserve the legacy preference reader.

## 12. Test Build Policy

For each bug fix or feature, read these rules, inspect and update source, verify
correctness and run `scripts/build.ps1` with the default `test` type. Run
`scripts/setup.ps1` first if dependencies are missing. Use `scripts/test.ps1`
for regression checks. The build clears only `build/test/` before compiling.
Keep the current version and leave `build/release/` untouched. Verify the
EXE name, version and build outcome and report them. Use `scripts/start.ps1`
to build and launch the development app.

## 13. Release Build Policy

Use `scripts/build.ps1 -BuildType release` only on explicit request or
confirmation that development is complete. Check source and version policy,
restore both engines with setup, and clear stale release output before building.
Use the locked release profile, stage the required runtime resources and build
the NSIS installer. Exclude debug artifacts, test data, test scripts and
development resources. After validation, remove intermediates and retain the
new EXE, its runtime directories and installer. Apply the final directory
cleanup in section 14. Only a separate Clean Source request includes these
deliverables in cleanup.

## 14. Build Directory Structure

For both Clean Source and Release Build, finish with exactly three direct
subdirectories under `build/` as listed below. Keep these directories even
when empty and create any that are missing. Remove every other direct
subdirectory and its generated contents, including hidden directories,
`llvm-test/` and all `preset-ui-*/` profiles. This rule applies to future
directory names as well. Verify each target under section 9 before removal.
If a target contains user data or its origin is uncertain, preserve it and
report the exception. Verify and report the final list of direct subdirectories.

The three directory names are protected. For Clean Source, remove confirmed
generated contents inside them under sections 9 and 10. For Release Build,
retain the shared dependencies, existing test output and new release
deliverables. Apply this cleanup once after validation when both tasks are
requested together, retaining the new release deliverables.

```text
build/
  deps/      Shared CPython, virtual environments, downloads and NLTK data
  test/      Debug executable and temporary .work/ tree
  release/   Release executable, runtime directories, NSIS installer and .work/
```

Scripts create these directories as needed. Each `.work/` holds profile-local
frontend output, Cargo target and generated configuration. Tauri also generates
`src-tauri/gen/schemas/`. npm installs `node_modules/` at the root. Ignore
all of these paths, including the whole `/build/` directory.

## 15. Build Artifact Naming Convention

Read the application version from `src-tauri/tauri.conf.json`. Set Tauri
`mainBinaryName` to `SrtToSpeech-{build_type}-{version}` with lowercase
`test` or `release`. Tauri adds the `.exe` extension. Preserve internal
runtime names and the NSIS convention `srt-to-speech_{version}_x64-setup.exe`.

## 16. Release Verification Checklist

- Follow sections 4–8 and verify version consistency, lockfiles and tests.
- Check exact EXE casing, Windows product version, x64 target, nonzero size
  and SHA-256. Verify installer metadata, signatures and required notices.
- Verify both engine imports, runtime directories and the installed app on
  Windows. Confirm release resources exclude project tests and debug output.
- Check that intermediates are gone and the new deliverables remain. Report
  paths, filenames, version, size, verification results and any limitations.
