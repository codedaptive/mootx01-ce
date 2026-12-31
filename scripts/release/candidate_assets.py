"""Validate candidate inputs and collect only the eight distributable assets."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import zipfile


# Only the 1.2 beta and RC namespace belongs to the candidate publisher.
TRAIN = re.compile(r'1\.2\.(?:0|[1-9][0-9]*)-(?:beta-[0-9]{2,}|rc[1-9][0-9]*)')
REPO = 'codedaptive/mootx01-ce'


def check(ok, reason):
    if not ok:
        raise SystemExit(reason)


def api(path):
    return json.loads(subprocess.check_output(['gh', 'api', f'repos/{REPO}/{path}']))


def version():
    import tomllib
    tag = tomllib.loads(Path('apps/mootx01/rust/Cargo.toml').read_text())['package']['version']
    check(TRAIN.fullmatch(tag), 'Stamp a 1.2.x-beta-NN or 1.2.x-rcN candidate before pushing.')
    return "v" + tag


def protections():
    # A ref can match unrelated rules. Require the actual release ruleset too;
    # fail closed on a missing field, access error or incomplete policy list.
    check(os.environ.get('GITHUB_REF_PROTECTED') == 'true', 'Unprotected candidate tag')
    ruleset = api('rulesets/18475214')
    check(ruleset['target'] == 'tag' and ruleset['enforcement'] == 'active' and
          ruleset['conditions']['ref_name'] == {'include': ['refs/tags/v*'], 'exclude': []} and
          {'creation', 'deletion', 'non_fast_forward'} <= {r['type'] for r in ruleset['rules']},
          'Release tag protections are missing or inactive')
    # The Azure subject identifies the environment, not the Git ref. Do not
    # rely on that subject to distinguish a tag from a branch.
    policy = api('environments/release')['deployment_branch_policy']
    check(policy and policy['custom_branch_policies'] is True and policy['protected_branches'] is False,
          'Require tag-only release environment rules')
    rules = api('environments/release/deployment-branch-policies?per_page=100')
    check(rules['total_count'] == len(rules['branch_policies']) == 1 and
          rules['branch_policies'][0]['type'] == 'tag' and rules['branch_policies'][0]['name'] == 'v*',
          'The release environment must accept version tags only')


def preflight():
    tag = version()
    check(os.environ['GITHUB_REF'] == 'refs/tags/' + tag, 'Tag and source version differ')
    protections()
    subprocess.run([sys.executable, 'scripts/release/verify_version.py', tag[1:]], check=True)
    check(api('git/ref/heads/candidate/1.2.x')['object']['sha'] == os.environ['GITHUB_SHA'],
          'A newer candidate superseded this run.')
    ref = api('git/ref/tags/' + tag)['object']
    if ref['type'] == 'tag':
        ref = api('git/tags/' + ref['sha'])['object']
    check(ref['type'] == 'commit' and ref['sha'] == os.environ['GITHUB_SHA'], 'Candidate tag moved')
    # Packages carry this manifest verbatim. Refuse non-community download URLs
    # before any signing job can embed them in a package or publish an archive.
    manifest = json.loads(Path('distribution/models.json').read_text())
    for package in manifest['packages']:
        check(package['url'].startswith(f'https://github.com/{REPO}/releases/download/'),
              'distribution/models.json contains a non-community model source')
    with open('distribution/required-models.tsv', newline='') as stream:
        rows = [r for r in csv.reader(stream, delimiter='\t') if r and not r[0].startswith('#')]
    check({r[1] for r in rows} == {'apple', 'linux'}, 'Both model platforms are required')
    releases = {}
    for model, platform, ref, name, digest, files in rows:
        if ref not in releases:
            releases[ref] = api('releases/tags/' + ref)
        release = releases[ref]
        check(not release['draft'] and any(a['name'] == name and a['state'] == 'uploaded'
              and a['digest'] == 'sha256:' + digest for a in release['assets']),
              f'Missing or mismatched public model: {model} ({platform})')
    with open(os.environ['GITHUB_OUTPUT'], 'a') as out:
        print('tag=' + tag, file=out)


def assets(tag):
    for platform in ('macos-arm64', 'linux-x86_64', 'linux-arm64', 'windows-x86_64', 'windows-arm64'):
        stem = f'mootx01-{tag}-{platform}'
        yield platform, stem + ('.zip' if platform.startswith('windows') else '.tar.gz')
        if platform == 'macos-arm64':
            yield platform + '-pkg', f'mootx01-{tag[1:]}-{platform}.pkg'
        if platform.startswith('windows'):
            yield platform + '-setup', f'mootx01-{tag[1:]}-{platform}-setup.exe'


def model_checksums():
    # fetch-release.sh verifies every required package against its pinned source
    # first. Bind the resulting per-file list to the signed outer archive so the
    # installers can verify the copy without a second set of model constants.
    root = Path('share/mootx01/models')
    members = sorted(root.rglob('*'))
    check(len(members) > 1, 'Empty model tree')
    with (root / 'SHA256SUMS').open('x', encoding='utf-8', newline='\n') as out:
        for member in members:
            check(not member.is_symlink(), 'Model links are not supported')
            if not member.is_file():
                continue
            name = member.relative_to(root).as_posix()
            check(not any(c in name for c in ('\r', '\n', '\\')), 'Invalid model path')
            checksum = hashlib.sha256()
            with member.open('rb') as f:
                for chunk in iter(lambda: f.read(1024 * 1024), b''):
                    checksum.update(chunk)
            # GNU text mode uses two spaces; install.ps1 consumes both bytes.
            print(f'{checksum.hexdigest()}  {name}', file=out)


def collect():
    tag = version()
    check(tag == os.environ['RELEASE_TAG'], 'Unexpected candidate version')
    output = Path('flat')
    output.mkdir()
    # Never glob the download tree: it also contains unsigned signing inputs.
    for folder, name in assets(tag):
        src = Path('assets', folder, name)
        check(src.is_file() and not src.is_symlink() and src.stat().st_size > 0, f'Missing {name}')
        if name.endswith(('.zip', '.tar.gz')):
            win = name.endswith('.zip')
            if win:
                with zipfile.ZipFile(src) as z:
                    check(z.testzip() is None, 'Corrupt ' + name)
                    paths = {p.replace('\\', '/') for p in z.namelist()}
            else:
                with tarfile.open(src, 'r:gz') as t:
                    paths = set()
                    aliases = {}
                    for member in t:
                        path = member.name.removeprefix('./')
                        if member.isfile():
                            paths.add(path)
                        elif member.issym() and path.startswith('lib/'):
                            check(path not in aliases, 'Duplicate runtime alias')
                            aliases[path] = member.linkname
            for exe in ('mootx01', 'mootai', 'moot-mgr'):
                check(exe + ('.exe' if win else '') in paths, 'Missing binary in ' + name)
            check('share/mootx01/models/THIRD_PARTY_MODEL_NOTICES.txt' in paths and
                  'share/mootx01/models/SHA256SUMS' in paths and 'share/mootx01/models.json' in paths, 'Missing model data in ' + name)
            if win:
                check({'DirectML.dll', 'lib/onnxruntime.dll'} <= paths, 'Missing Windows runtime')
            elif folder.startswith('linux'):
                # Both loader names must point directly to one packaged sibling.
                target = aliases.get('lib/libonnxruntime.so', '')
                check(set(aliases) == {'lib/libonnxruntime.so', 'lib/libonnxruntime.so.1'} and
                      not paths.intersection(aliases) and target == aliases['lib/libonnxruntime.so.1'] and
                      target.startswith('libonnxruntime.so.1.') and '/' not in target and
                      {'lib/' + target, 'lib/LICENSE', 'lib/ThirdPartyNotices.txt'} <= paths,
                      'Incomplete Linux runtime in ' + name)
            else:
                check(any('.bundle/' in p for p in paths), 'Missing Swift bundles')
        shutil.copyfile(src, output / name)
    with open(output / 'checksums.txt', 'x') as out:
        for _, name in assets(tag):
            with (output / name).open('rb') as f:
                print(hashlib.file_digest(f, 'sha256').hexdigest(), name, sep='  ', file=out)


def verify_stage():
    # The signing job pins the exact manifest independently of the download.
    # Reconstruct it from all eight files so the publisher can use flat/* only
    # when it has exactly the same payload that passed native validation.
    tag = version()
    check(tag == os.environ['RELEASE_TAG'], 'Unexpected staged tag')
    root = Path('flat')
    names = [name for _, name in assets(tag)]
    check({p.name for p in root.iterdir()} == set(names) | {'checksums.txt', 'checksums.txt.minisig'},
          'Unexpected staged file set')
    check(all(p.is_file() and not p.is_symlink() and p.stat().st_size for p in root.iterdir()),
          'Invalid staged file')
    manifest = (root / 'checksums.txt').read_bytes()
    check(hashlib.sha256(manifest).hexdigest() == os.environ['STAGED_MANIFEST'], 'Wrong staged manifest')
    lines = []
    for name in names:
        with (root / name).open('rb') as f:
            lines.append(hashlib.file_digest(f, 'sha256').hexdigest() + '  ' + name + '\n')
    check(''.join(lines).encode() == manifest, 'Staged asset digest mismatch')


if __name__ == '__main__':
    {'version': lambda: print(version()), 'protections': protections, 'preflight': preflight, 'collect': collect,
     'model-checksums': model_checksums, 'verify-stage': verify_stage}[sys.argv[1]]()
