// Package the native Release build. Use the system tar (bsdtar on Windows).
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  copyFileSync, cpSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync,
} from 'node:fs';
import { basename, join, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const windows = process.platform === 'win32';
const binary = windows ? 'visualvim.exe' : 'visualvim';
// Windows ships bsdtar, which supports ZIP. Git for Windows may also put GNU tar on PATH.
export const tar = windows ? join(process.env.SystemRoot, 'System32', 'tar.exe') : 'tar';

export function createPackage(executable, destination) {
  const version = execFileSync(executable, ['--version'], { encoding: 'utf8' }).trim();
  if (!/^visualvim \d+\.\d+\.\d+[-+.\w]*$/.test(version)) throw Error('Versión inválida');
  const name = [version.replace(' ', '-'), windows ? 'windows' : process.platform, process.arch].join('-');
  const filename = name + (windows ? '.zip' : '.tar.gz');
  mkdirSync(destination, { recursive: true });
  const stage = mkdtempSync(join(destination, '.visualvim-'));
  try {
    const bundle = join(stage, name);
    mkdirSync(bundle);
    copyFileSync(executable, join(bundle, binary));
    copyFileSync(join(root, 'INSTALL.md'), join(bundle, 'INSTALL.md'));
    copyFileSync(join(root, 'INSTALL.en.md'), join(bundle, 'INSTALL.en.md'));
    cpSync(join(root, 'assets', 'nvim'), join(bundle, 'assets', 'nvim'), {
      recursive: true,
      filter(path) {
        const file = lstatSync(path);
        return file.isDirectory() || (file.isFile() && /\.(lua|vim)$/.test(path));
      },
    });
    const archive = join(stage, filename);
    const flags = windows ? ['-a', '-cf'] : ['-czf'];
    execFileSync(tar, [...flags, filename, name], { cwd: stage });
    const hash = createHash('sha256').update(readFileSync(archive)).digest('hex');
    writeFileSync(archive + '.sha256', hash + '  ' + filename + '\n');
    const output = join(destination, filename);
    renameSync(archive, output);
    renameSync(archive + '.sha256', output + '.sha256');
    return { archive: output, name, binary };
  } finally {
    rmSync(stage, { recursive: true, force: true, maxRetries: 3 });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === import.meta.filename) {
  const build = execFileSync('cargo', [
    'build', '--release', '--locked', '--bin', 'visualvim', '--message-format=json-render-diagnostics',
  ], { cwd: root, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  const executable = build.trim().split('\n').map(line => JSON.parse(line))
    .find(item => item.target?.name === 'visualvim' && item.executable)?.executable;
  if (!executable || basename(executable) !== binary) throw Error('Falta el ejecutable nativo');
  const { archive } = createPackage(executable, join(root, 'target', 'dist'));
  console.log(archive);
  console.log(archive + '.sha256');
}
