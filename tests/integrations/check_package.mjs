// Exercise the installed IDE from an unrelated workspace, with spaces in both paths.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
  copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, unlinkSync, writeFileSync,
} from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { basename, join } from 'node:path';
import { createPackage, tar } from '../../tools/package.mjs';
import { exe, openEditor } from '../support/terminal.mjs';

const folder = mkdtempSync(join(tmpdir(), 'VisualVim instalación '));
const project = join(folder, 'Proyecto local');
const source = join(project, 'prueba.cs');
const read = file => readFileSync(file, 'utf8').trim();

async function edit(executable, bundled) {
  const info = execFileSync(executable, ['--doctor'], { cwd: project, encoding: 'utf8' });
  assert(info.includes(bundled ? 'assets' : 'Integrados en el ejecutable'), info);
  const report = join(project, bundled ? 'bundle.txt' : 'standalone.txt');
  writeFileSync(source, '// ORIGINAL\n');
  const ui = openEditor(folder, source, { executable });
  try {
    await ui.expect('ORIGINAL');
    ui.send(`:lua vim.fn.writefile({debug.getinfo(VisualVimFile,'S').source:sub(2)},'${basename(report)}')\r`);
    await ui.wait('ruta real de navigation.lua', () => existsSync(report) && read(report));
    const runtime = realpathSync(read(report));
    if (bundled) {
      assert.equal(runtime, realpathSync(join(bundled, 'navigation.lua')));
    } else {
      assert.equal(basename(runtime), 'navigation.lua');
    }
    ui.send('A EDITADO\x1b');
    await ui.expect('EDITADO');
    ui.send(':w\r');
    await ui.wait('guardado', () => read(source) === '// ORIGINAL EDITADO');
    await ui.quit();
    if (!bundled) assert(!existsSync(runtime), 'Los recursos temporales siguen presentes');
  } finally {
    await ui.dispose();
  }
}

try {
  const { archive, name, binary } = createPackage(exe, folder);
  const hash = createHash('sha256').update(readFileSync(archive)).digest('hex');
  assert.equal(read(archive + '.sha256'), hash + '  ' + basename(archive));
  execFileSync(tar, ['-xf', basename(archive)], { cwd: folder });
  const install = join(folder, name);
  const executable = join(install, binary);
  const runtime = join(install, 'assets', 'nvim');
  assert(existsSync(join(install, 'INSTALL.md')));
  assert(existsSync(join(install, 'INSTALL.en.md')));
  mkdirSync(join(project, 'assets', 'nvim'), { recursive: true });
  writeFileSync(join(project, 'assets', 'nvim', 'init.lua'), "error('Unexpected project runtime')");
  await edit(executable, runtime);

  unlinkSync(join(runtime, 'groups.lua'));
  const broken = spawnSync(executable, ['--doctor'], { cwd: project, encoding: 'utf8' });
  assert.notEqual(broken.status, 0, broken.stdout);
  assert.match(broken.stderr, /groups\.lua/);

  const standalone = join(folder, binary);
  copyFileSync(executable, standalone);
  await edit(standalone);
  console.log('Paquete, recursos, edición y ejecutable autónomo OK');
} finally {
  await rm(folder, { recursive: true, force: true, maxRetries: 5 });
}
