"""Fetch Microsoft's C++ compiler (MSVC) and the Windows SDK into one folder,
without installing anything, for a PC without Visual Studio.

    portable_msvc.py <folder> [--accept-license]

The packages come from Microsoft's own Visual Studio 2022 Build Tools channel,
each checked against the SHA-256 the channel's manifest gives for it. Nothing is
registered with Windows: the Windows SDK installers are only unpacked
(msiexec /a, an administrative image) into <folder>. Deleting <folder> removes
all of it.

Writes <folder>/env.json: the PATH, INCLUDE and LIB entries a build needs,
relative to <folder>.
Using these packages means accepting the Visual Studio Build Tools licence;
without --accept-license the licence is shown and confirmed interactively.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
import zipfile

CHANNEL = 'https://aka.ms/vs/17/release/channel'
# The versions the project is built and tested with.
MSVC_VERSION = '14.44.17.14'
SDK_PACKAGE = 'Win11SDK_10.0.26100'
MSVC_PACKAGES = [
    ('Tools.HostX64.TargetX64.base', None),
    ('Tools.HostX64.TargetX64.Res.base', 'en-US'),
    ('CRT.Headers.base', None),
    ('CRT.x64.Desktop.base', None),   # the static CRT (libcmt, libcpmt, libvcruntime)
    ('CRT.x64.Store.base', None),     # despite its name: msvcrt, vcruntime, oldnames, ... in lib/x64
    ('CRT.Redist.X64.base', None),  # vcruntime DLLs for prebuilt build tools (glslang)
]
SDK_INSTALLERS = [
    'Windows SDK for Windows Store Apps Headers-x86_en-us.msi',
    'Windows SDK Desktop Headers x86-x86_en-us.msi',
    'Windows SDK Desktop Headers x64-x86_en-us.msi',
    # Most of Include/<version>/shared (winapifamily.h, ...) is in these two.
    'Windows SDK for Windows Store Apps Headers OnecoreUap-x86_en-us.msi',
    'Windows SDK OnecoreUap Headers x86-x86_en-us.msi',
    'Windows SDK for Windows Store Apps Libs-x86_en-us.msi',
    'Windows SDK Desktop Libs x64-x86_en-us.msi',
    'Universal CRT Headers Libraries and Sources-x86_en-us.msi',
    'Windows SDK for Windows Store Apps Tools-x86_en-us.msi',
    'Windows SDK Desktop Tools x64-x86_en-us.msi',
]


def fetch(url):
    with urllib.request.urlopen(url) as response:
        return response.read()


def download(payload, destination):
    """One manifest payload, checked against its SHA-256."""
    expected = payload['sha256'].lower()
    if destination.exists() and hashlib.sha256(destination.read_bytes()).hexdigest() == expected:
        return destination
    print(f"  {payload['fileName']} ({payload.get('size', 0) // 1048576} MB)", flush=True)
    data = fetch(payload['url'])
    if hashlib.sha256(data).hexdigest() != expected:
        raise SystemExit(f"{payload['fileName']}: SHA-256 does not match the manifest")
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_bytes(data)
    return destination


def numeric(version):
    return [int(part) for part in version.split('.')]


def confirm_license(channel, accepted):
    url = 'https://go.microsoft.com/fwlink/?LinkId=2179911'
    for item in channel.get('channelItems', []):
        if item.get('id') == 'Microsoft.VisualStudio.Product.BuildTools':
            for resource in item.get('localizedResources', []):
                if resource.get('language', '').lower() == 'en-us' and resource.get('license'):
                    url = resource['license']
    print('The C++ compiler and the Windows SDK are Microsoft software under the')
    print(f'Visual Studio Build Tools licence: {url}')
    if accepted:
        print('Licence accepted with -AcceptMsvcLicense.')
        return
    if not sys.stdin.isatty():
        raise SystemExit('Accept the licence with -AcceptMsvcLicense, or install Visual Studio 2022 Build Tools yourself.')
    if input('Accept it and download them (about 400 MB, removed again after the build)? [y/N] ').strip().lower() not in ('y', 'yes'):
        raise SystemExit('Licence not accepted: nothing downloaded.')


def unpack_vsix(archive, folder):
    """A .vsix is a zip; the files to install are under Contents/."""
    with zipfile.ZipFile(archive) as package:
        for member in package.infolist():
            name = urllib.parse.unquote(member.filename)
            if not name.startswith('Contents/') or name.endswith('/'):
                continue
            target = folder / name[len('Contents/'):]
            target.parent.mkdir(parents=True, exist_ok=True)
            with package.open(member) as source, open(target, 'wb') as out:
                shutil.copyfileobj(source, out)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('folder')
    parser.add_argument('--accept-license', action='store_true')
    args = parser.parse_args()
    folder = Path(args.folder).resolve()
    env_file = folder / 'env.json'
    if env_file.exists():
        print(f'Already unpacked: {folder}')
        return 0

    channel = json.loads(fetch(CHANNEL))
    confirm_license(channel, args.accept_license)
    manifest_item = next(item for item in channel['channelItems']
                         if item['id'] == 'Microsoft.VisualStudio.Manifests.VisualStudio')
    # The channel's SHA-256 for the manifest itself never matches what is
    # served (it was computed before signing), so only the HTTPS download
    # vouches for it; every package it lists is checked against it.
    manifest = json.loads(fetch(manifest_item['payloads'][0]['url']).decode('utf-8'))
    packages = manifest['packages']

    version = MSVC_VERSION
    pattern = re.compile(r'Microsoft\.VC\.(\d+\.\d+\.\d+\.\d+)\.Tools\.HostX64\.TargetX64\.base$')
    available = sorted({m.group(1) for p in packages if (m := pattern.match(p['id']))}, key=numeric)
    if version not in available:
        if not available:
            raise SystemExit('The Build Tools manifest lists no MSVC compiler')
        print(f'MSVC {version} is no longer offered; using {available[-1]}')
        version = available[-1]

    downloads = folder / 'downloads'
    print(f'MSVC {version}', flush=True)
    for suffix, language in MSVC_PACKAGES:
        wanted = f'Microsoft.VC.{version}.{suffix}'
        matches = [p for p in packages if p['id'] == wanted
                   and (language is None or (p.get('language') or '').lower() == language.lower())]
        if not matches:
            raise SystemExit(f'The Build Tools manifest has no {wanted}')
        for payload in matches[0].get('payloads', []):
            archive = download(payload, downloads / 'vc' / Path(payload['fileName']).name)
            unpack_vsix(archive, folder)

    sdk = next((p for p in packages if p['id'] == SDK_PACKAGE), None)
    if sdk is None:
        raise SystemExit(f'The Build Tools manifest has no {SDK_PACKAGE}')
    print(f'Windows SDK {sdk["version"]}', flush=True)
    payloads = {p['fileName'].replace('\\', '/'): p for p in sdk['payloads']}
    cabs = {name.rsplit('/', 1)[-1]: p for name, p in payloads.items() if name.lower().endswith('.cab')}
    sdk_downloads = downloads / 'sdk'
    installers = []
    for installer in SDK_INSTALLERS:
        payload = payloads.get(f'Installers/{installer}')
        if payload is None:
            raise SystemExit(f'{SDK_PACKAGE} has no {installer}')
        msi = download(payload, sdk_downloads / installer)
        installers.append(msi)
        # An installer's cabinets sit next to it; their names are in the .msi.
        data = msi.read_bytes()
        for name, cab in cabs.items():
            if name.encode('ascii') in data:
                download(cab, sdk_downloads / name)
    sdk_folder = folder / 'sdk'
    sdk_folder.mkdir(exist_ok=True)
    for msi in installers:
        # msiexec cannot be given a path it cannot print in the system code
        # page; unpack in a temporary folder and move the result.
        with tempfile.TemporaryDirectory(prefix='goodjob-sdk-') as scratch:
            staged_msi = Path(scratch) / 'package'
            staged_msi.mkdir()
            for file in [msi] + [sdk_downloads / name for name in cabs if (sdk_downloads / name).exists()
                                 and name.encode('ascii') in msi.read_bytes()]:
                shutil.copyfile(file, staged_msi / file.name)
            image = Path(scratch) / 'image'
            result = subprocess.run(['msiexec.exe', '/a', str(staged_msi / msi.name), '/quiet', '/qn',
                                     f'TARGETDIR={image}'])
            if result.returncode != 0:
                raise SystemExit(f'Unpacking {msi.name} failed (msiexec exit code {result.returncode})')
            kits = image / 'Windows Kits' / '10'
            if kits.exists():
                shutil.copytree(kits, sdk_folder, dirs_exist_ok=True)
    shutil.rmtree(downloads)

    msvc = max((folder / 'VC' / 'Tools' / 'MSVC').iterdir(), key=lambda p: numeric(p.name))
    sdk_version = max((p for p in (sdk_folder / 'Include').iterdir() if (p / 'um' / 'windows.h').exists()),
                      key=lambda p: numeric(p.name)).name
    redist = sorted((folder / 'VC' / 'Redist' / 'MSVC').glob('*/x64/Microsoft.VC*.CRT'))
    include = [msvc / 'include'] + [sdk_folder / 'Include' / sdk_version / part
                                    for part in ('ucrt', 'shared', 'um', 'winrt', 'cppwinrt')]
    lib = [msvc / 'lib' / 'x64', sdk_folder / 'Lib' / sdk_version / 'ucrt' / 'x64',
           sdk_folder / 'Lib' / sdk_version / 'um' / 'x64']
    path = [msvc / 'bin' / 'Hostx64' / 'x64', sdk_folder / 'bin' / sdk_version / 'x64'] + redist[-1:]
    required = [msvc / 'bin' / 'Hostx64' / 'x64' / 'cl.exe', sdk_folder / 'bin' / sdk_version / 'x64' / 'rc.exe',
                sdk_folder / 'bin' / sdk_version / 'x64' / 'mt.exe',
                sdk_folder / 'Lib' / sdk_version / 'um' / 'x64' / 'kernel32.lib',
                sdk_folder / 'Lib' / sdk_version / 'ucrt' / 'x64' / 'ucrt.lib',
                msvc / 'lib' / 'x64' / 'libcmt.lib', msvc / 'lib' / 'x64' / 'oldnames.lib',
                msvc / 'lib' / 'x64' / 'msvcrt.lib']
    missing = [str(file) for file in required if not file.exists()]
    if missing:
        raise SystemExit('Unpacked, but these are missing:\n  ' + '\n  '.join(missing))
    # Relative to <folder>, so the folder can be moved.
    def relative(paths):
        return [os.path.relpath(p, folder) for p in paths]
    env_file.write_text(json.dumps({
        'PATH': relative(path), 'INCLUDE': relative(include), 'LIB': relative(lib),
        'WindowsSdkDir': os.path.relpath(sdk_folder, folder), 'WindowsSDKVersion': sdk_version,
    }, indent=1), encoding='utf-8')
    print(f'Compiler ready: MSVC {msvc.name}, Windows SDK {sdk_version}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
