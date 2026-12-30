"""Place the pinned native ONNX Runtime and its notices in a Rust candidate."""
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile
import zipfile


# Linux x64 includes the CUDA provider. ARM64 uses the CPU distribution.
LINUX = {
    'x86_64': ('1.30.1', 'x64-gpu_cuda13', '943e980d9d3d0c0d444132760d38485d691d322d46527c52aa737c2a4a655370'),
    'arm64': ('1.30.0', 'aarch64', 'e16a27a8ed330bbc698df7330b0cf56e722f354e3bcc92118682c74ef3c3e3da'),
}
NUGET = 'https://www.nuget.org/api/v2/package/Microsoft.Windows.AI.MachineLearning/2.6.93'
NUGET_SHA = '219bd7862a617f63f95e598c1c7e3b7c21c1e0fa28bf54ff9e6484d72ff6eba6'


def windows(archive, arch, lib):
    rid = {'x86_64': 'win-x64', 'arm64': 'win-arm64'}[arch]
    with zipfile.ZipFile(archive) as z:
        for name in ('license.txt', 'ThirdPartyNotices.txt'):
            (lib / name).write_bytes(z.read(name))
        for name in ('onnxruntime.dll', 'Microsoft.Windows.AI.MachineLearning.dll', 'DirectML.dll'):
            # DirectML is loaded relative to the executable, not the ONNX library.
            dest = Path(name) if name == 'DirectML.dll' else lib / name
            dest.write_bytes(z.read(f'runtimes/{rid}/native/{name}'))


def linux(archive, root, lib):
    with tarfile.open(archive, 'r:gz') as t:
        for m in t:
            # Write only named files; never extract paths or links from the tar.
            if not m.isfile():
                continue
            name = Path(m.name).name
            if m.name in (root + '/LICENSE', root + '/ThirdPartyNotices.txt'):
                pass
            elif (m.name == root + '/lib/' + name and name.startswith('libonnxruntime')
                  and '.so' in name and not name.startswith('libonnxruntime_providers_tensorrt.')):
                pass
            else:
                continue
            with t.extractfile(m) as src, (lib / name).open('xb') as dest:
                shutil.copyfileobj(src, dest)
    # The pinned packages use a single versioned object and two SONAME aliases.
    objects = list(lib.glob('libonnxruntime.so.1.*'))
    if len(objects) != 1:
        raise SystemExit('Expected one versioned ONNX Runtime')
    for alias in ('libonnxruntime.so', 'libonnxruntime.so.1'):
        (lib / alias).symlink_to(objects[0].name)
    if not all((lib / n).is_file() for n in ('LICENSE', 'ThirdPartyNotices.txt')):
        shutil.copyfile('distribution/THIRD_PARTY_RUNTIME_NOTICES.txt', lib / 'THIRD_PARTY_RUNTIME_NOTICES.txt')


def main(platform, arch):
    if platform == 'linux':
        version, flavor, digest = LINUX[arch]
        root = f'onnxruntime-linux-{flavor}-{version}'
        url = f'https://github.com/microsoft/onnxruntime/releases/download/v{version}/{root}.tgz'
    elif platform == 'windows':
        url, digest = NUGET, NUGET_SHA
    else:
        raise SystemExit('Unsupported runtime platform')
    with tempfile.TemporaryDirectory() as tmp:
        archive = Path(tmp, 'runtime')
        subprocess.run(['curl', '--proto', '=https', '--proto-redir', '=https', '-fsSL', '-o', str(archive), url], check=True)
        # Stream the GPU package without depending on Python 3.11 on Jammy.
        checksum = hashlib.sha256()
        with archive.open('rb') as f:
            for chunk in iter(lambda: f.read(1024 * 1024), b''):
                checksum.update(chunk)
        if checksum.hexdigest() != digest:
            raise SystemExit('Runtime digest mismatch')
        lib = Path('lib')
        lib.mkdir()
        if platform == 'linux':
            linux(archive, root, lib)
        else:
            windows(archive, arch, lib)


if __name__ == '__main__':
    main(*sys.argv[1:])
