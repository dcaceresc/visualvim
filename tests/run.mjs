// Run each scenario in a fresh process. Some checks change PATH or terminal state.
import { spawnSync } from 'node:child_process';
import { readdirSync } from 'node:fs';
import { join } from 'node:path';
import { root } from './support/terminal.mjs';

const groups = ['editor', 'workspace', 'ui', 'integrations', 'dotnet'];
const linuxOnly = new Set(['check_files.mjs', 'check_github.mjs']);
if (process.platform === 'linux') groups.push('linux');

function scenarios(group) {
  const directory = join(import.meta.dirname, group);
  const suffix = group === 'linux' ? '.py' : '.mjs';
  const files = readdirSync(directory)
    .filter(name => name.startsWith('check_') && name.endsWith(suffix))
    .filter(name => process.platform === 'linux' || !linuxOnly.has(name))
    .sort();
  if (!files.length) throw Error('No hay pruebas en ' + directory);
  return files.flatMap(name => {
    const file = `tests/${group}/${name}`;
    return name === 'check_debug.py' ? [[file], [file, '--attach']] : [[file]];
  });
}

const args = new Set(process.argv.slice(2));
const list = args.delete('--list');
const help = args.delete('--help');
if (help || [...args].some(group => !groups.includes(group))) {
  console.log('Uso: node tests/run.mjs [--list] [' + groups.join(' | ') + '] ...');
  console.log('Sin grupos se ejecutan todas las pruebas de integración de la plataforma.');
  process.exit(help ? 0 : 2);
}

const checks = (args.size ? [...args] : groups).flatMap(scenarios);
for (const [index, command] of checks.entries()) {
  const python = command[0].endsWith('.py');
  const label = [python ? 'python3' : 'node', ...command].join(' ');
  if (list) {
    console.log(label);
    continue;
  }
  console.log(`\n[${index + 1}/${checks.length}] ${label}`);
  const result = spawnSync(python ? 'python3' : process.execPath, command, {
    cwd: root,
    stdio: 'inherit',
  });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    console.error('Falló ' + label);
    process.exit(result.status ?? 1);
  }
}
if (!list) console.log(`\nPruebas de integración aprobadas · ${checks.length}/${checks.length}`);
