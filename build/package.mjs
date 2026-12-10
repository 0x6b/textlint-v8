import { chmodSync, copyFileSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const targets = {
  'linux-x64': 'x86_64-unknown-linux-gnu',
  'linux-arm64': 'aarch64-unknown-linux-gnu',
  'darwin-arm64': 'aarch64-apple-darwin',
  'win32-x64': 'x86_64-pc-windows-msvc',
  'win32-arm64': 'aarch64-pc-windows-msvc',
};
const platforms = Object.keys(targets);
const [platform, binary, buildLog, output] = process.argv.slice(2);
if (!platforms.includes(platform) || !binary || !buildLog || !output || process.argv.length !== 6) {
  console.error(`Usage: node build/package.mjs <${platforms.join('|')}> <binary> <cargo-build.jsonl> <output-directory>`);
  process.exit(1);
}

const messages = readFileSync(buildLog, 'utf8').split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));
if (messages.at(-1)?.reason !== 'build-finished' || !messages.at(-1).success) {
  throw new Error('Expected JSON messages from a successful Cargo build');
}
const executablePath = realpathSync(binary);
const binaryPackage = messages.find(m => m.reason === 'compiler-artifact' && m.target.name === 'textlint-v8' &&
  m.target.kind.includes('bin') && m.executable && resolve(m.executable) === resolve(binary));
if (!binaryPackage) throw new Error(`Cargo build logs do not identify the textlint-v8 executable: ${binary}`);
const outDirs = new Set(messages.filter(m => m.reason === 'build-script-executed' && m.package_id === binaryPackage.package_id)
  .map(m => m.out_dir));
if (outDirs.size !== 1) throw new Error('Expected one textlint-v8 OUT_DIR for the executable');
const noticeFile = 'THIRD_PARTY_NOTICES.txt';
const noticePath = join([...outDirs][0], noticeFile);
const notice = readFileSync(noticePath, 'utf8');
const target = targets[platform];
const markers = [`V8 prebuilt target: ${target}`, 'RUSTY_V8 158.0.0 PREBUILT LICENSES AND NOTICES',
  'EMBEDDED NPM PACKAGES', 'KUROMOJIN ANALYZER AND DICTIONARY', 'Nara Institute of Science', 'NO WARRANTY'];
for (const marker of markers) {
  if (!notice.includes(marker)) throw new Error(`${noticePath} is missing ${marker}`);
}

const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const version = cargo.split('[package]')[1].split('\n[')[0].match(/^version = "([^"]+)"\r?$/m)[1];
const shared = {
  version,
  license: 'MIT',
  repository: { type: 'git', url: 'git+https://github.com/0x6b/textlint-v8.git' },
  publishConfig: { access: 'public' },
};
const [os, cpu] = platform.split('-');
const packages = [
  ['textlint-v8', {
    ...shared,
    name: '@0x6b/textlint-v8',
    description: 'Standalone textlint runner powered by V8',
    engines: { node: '>=18' },
    bin: { 'textlint-v8': 'bin/textlint-v8.cjs' },
    files: ['bin'],
    optionalDependencies: Object.fromEntries(platforms.map(p => [`@0x6b/textlint-v8-${p}`, version])),
  }, join(root, 'build/textlint-v8.cjs'), 'textlint-v8.cjs'],
  [`textlint-v8-${platform}`, {
    ...shared,
    name: `@0x6b/textlint-v8-${platform}`,
    description: `Native textlint-v8 binary for ${platform}`,
    os: [os],
    cpu: [cpu],
    ...(os === 'linux' ? { libc: ['glibc'] } : {}),
    files: ['bin', noticeFile],
  }, executablePath, os === 'win32' ? 'textlint-v8.exe' : 'textlint-v8'],
];

for (const [directory, manifest, source, executable] of packages) {
  const destination = resolve(output, directory);
  mkdirSync(join(destination, 'bin'), { recursive: true });
  writeFileSync(join(destination, 'package.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  copyFileSync(source, join(destination, 'bin', executable));
  chmodSync(join(destination, 'bin', executable), 0o755);
  for (const file of ['LICENSE', 'README.md']) copyFileSync(join(root, file), join(destination, file));
  if (manifest.files.includes(noticeFile)) copyFileSync(noticePath, join(destination, noticeFile));
  console.log(destination);
}
