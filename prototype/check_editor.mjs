// Exercise project selection, navigation and editing in an isolated workspace.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { openEditor } from './test_terminal.mjs';

// Each scenario starts with a fresh document list. check_session covers reopening.
process.env.VISUALVIM_NO_SESSION = '1';
const folder = mkdtempSync(join(tmpdir(), 'VisualVim editor á '));
const root = join(folder, 'Solución');
const api = join(root, 'Mi API');
const solution = join(root, 'Demo.slnx');
const project = join(api, 'Backend.csproj');
const file = join(api, 'beta file.txt');
const state = join(folder, 'state', 'visualvim-poc', 'selections');
const themeFile = join(folder, 'state', 'visualvim-poc', 'theme');
const themeKey = '\x1bt';
async function checkTheme({ send, wait }, label, background, color) {
  const path = join(root, label);
  send(":lua vim.fn.writefile({vim.o.background, tostring(vim.api.nvim_get_hl(0,{name='Normal'}).bg)},'" + label + "')\r");
  await wait(label, () => existsSync(path) &&
    readFileSync(path, 'utf8').trim().replaceAll('\r', '') === background + '\n' + color, 4000);
}
const f2 = '\x1bOQ',
  f3 = '\x1bOR',
  f7 = '\x1b[18~';

async function session(test) {
  const ui = openEditor(folder, solution);
  try {
    await test(ui);
    await ui.quit();
  } finally {
    await ui.dispose();
  }
}

try {
  mkdirSync(join(api, 'Properties'), { recursive: true });
  writeFileSync(solution, '<Solution><Project Path="Mi API/Backend.csproj"/></Solution>');
  writeFileSync(
    project,
    '<Project Sdk="Microsoft.NET.Sdk.Web"><PropertyGroup><TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>',
  );
  writeFileSync(
    join(api, 'Properties', 'launchSettings.json'),
    JSON.stringify({
      profiles: { http: { commandName: 'Project' }, https: { commandName: 'Project' } },
    }),
  );
  writeFileSync(join(api, 'alpha.txt'), 'FIRST_LINE\nuniqueNeedle\n');
  writeFileSync(file, 'SECOND_LINE\n');
  execFileSync('git', ['init', '-q'], { cwd: root });
  const landing = openEditor(folder, root);
  try {
    const { send, expect, row, wait } = landing;
    const shows = (text) =>
      Array.from({ length: 45 }, (_, i) => row(i)).some((line) => line.includes(text));
    await expect('Abrir archivo', 5000);
    assert(row(2).startsWith('> Inicio', 34));
    const y = Array.from({ length: 45 }, (_, i) => i).find((i) => row(i).includes('Abrir archivo'));
    const x = row(y).indexOf('Abrir archivo') + 1;
    const home = '\x1b[<0;' + x + ';' + (y + 1);
    send(home + 'M');
    await sleep(180);
    assert(shows('Abrir archivo') && !shows('> Búsqueda'));
    send('\x1b[<0;1;3m');
    await sleep(180);
    assert(shows('Abrir archivo') && !shows('> Búsqueda'));
    send(home + 'M' + home + 'm');
    await expect('> Búsqueda', 3000);
    send('\x1b');
    await expect('Abrir archivo', 3000);
    const tasks = '\x1b[<0;' + (row(44).indexOf('F6 Tareas') + 1) + ';45';
    send(tasks + 'M' + tasks + 'm');
    await expect('Tareas .NET', 3000);
    assert(row(2).startsWith('• Inicio', 34));
    send('/zzzzzz');
    await expect('Sin coincidencias', 3000);
    assert(!shows('> Sin coincidencias'));
    send('\x1b');
    await expect('Tareas .NET', 3000);
    send('\x1b');
    await expect('> Editor', 3000);
    assert(row(2).startsWith('> Inicio', 34));
    send('\x1bh');
    await expect('Ayuda · Editor', 3000);
    send('\x1b');
    await expect('> Editor', 3000);
    await wait('rama con cambios', () => row(0).includes('*]'), 4000);
    await wait('Git y destino en la barra', () => /⎇ .*\* .*Conectado .*\.NET 10\.0/.test(row(44)), 4000);
    const framework = '\x1b[<0;' + (row(44).indexOf('.NET 10.0') + 1) + ';45';
    send(framework + 'M' + framework + 'm');
    await expect('> Proyecto', 3000);
    send('\x1b');
    await expect('> Editor', 3000);
    const branch = '\x1b[<0;' + (row(44).indexOf('*') + 1) + ';45';
    send(branch + 'M' + branch + 'm');
    await expect('Rama y cambios locales', 3000);
    send('\x1b');
    await expect('> Editor', 3000);
    const git = '\x1b[<0;' + (row(0).indexOf('*]') + 1) + ';1';
    send(git + 'M' + git + 'm');
    await expect('Rama y cambios locales', 3000);
    await expect('Nuevo    Demo.slnx', 4000);
    send('\x1b');
    await expect('> Editor', 3000);
    send('\x1b[17~');
    await expect('Paneles y diagnóstico', 3000);
    send('/hot');
    await expect('Buscar tarea · hot', 3000);
    await wait('filtro F6', () => shows('> w  Hot Reload') && !shows('b  Compilar'), 3000);
    send('\x1b');
    await expect('Tareas .NET', 3000);
    send('\x1b');
    await expect('> Editor', 3000);
    send(f3 + 'beta');
    await expect('Vista previa', 3000);
    await expect('SECOND_LINE', 3000);
    send('\x1bh');
    await expect('Ayuda · Búsqueda', 3000);
    send('\x1b');
    await expect('> Búsqueda', 3000);
    send('\x1b');
    await expect('> Editor', 3000);
    send('iNUEVO_DOCUMENTO');
    await expect('NUEVO_DOCUMENTO', 3000);
    assert(!shows('Abrir archivo'));
    send('\x1b');
    await sleep(220);
    await landing.quit();
  } finally {
    await landing.dispose();
  }
  const direct = openEditor(folder, file);
  try {
    const { send, expect, row, wait } = direct;
    await expect('SECOND_LINE', 4000);
    assert(!Array.from({ length: 45 }, (_, i) => row(i)).some((s) => s.includes('Abrir archivo')));
    await wait('pestaña del archivo abierto', () => row(2).startsWith('> beta file.txt', 34), 4000);
    send(':setlocal expandtab shiftwidth=4 fileformat=dos\r');
    send('05l');
    await wait('columna, sangría y formato', () => row(44).includes('Ln 1, Col 6 │ Espacios: 4 │ UTF-8 │ CRLF'), 4000);
    send(':setlocal noexpandtab tabstop=3 fileformat=unix\r');
    await wait('cambio de formato', () => row(44).includes('Tab: 3 │ UTF-8 │ LF'), 4000);
    // Query the actual embedded editor after startup and filetype initialization.
    const report = join(root, 'ui9-highlights.json');
    send(":lua vim.fn.writefile({vim.json.encode(vim.api.nvim_get_hl(0,{}))},'ui9-highlights.json')\r");
    await wait('tema compartido de Neovim', () => existsSync(report) && readFileSync(report).length > 0, 4000);
    const hl = JSON.parse(readFileSync(report, 'utf8'));
    assert.equal(hl.Normal.bg, 0x0c0f16);
    assert.equal(hl.Normal.fg, 0xf0f2fa);
    assert.equal(hl.Keyword.fg, 0x91c4ed);
    assert.equal(hl.String.fg, 0xefbb9d);
    assert.equal(hl.Comment.fg, 0x83be8a);
    assert.equal(hl.Comment.italic, true);
    assert.equal(hl.Type.fg, 0x84d6cd);
    assert.equal(hl.VisualVimPausedLine.bg, 0x3c3225);
    assert.equal(hl.VisualVimPausedLine.underline, true);
    assert.equal(hl.VisualVimPausedLine.fg, undefined);
    assert.equal(hl.VisualVimBreakpoint.fg, hl.DiagnosticError.fg);
    assert.equal(hl.VisualVimPending.fg, hl.DiagnosticWarn.fg);
    assert.equal(hl.VisualVimPause.fg, hl.DiagnosticWarn.fg);
    assert.equal(hl.NormalFloat.bg, 0x0e1119);
    assert.equal(hl.Visual.bg, 0x3399ff);
    assert.equal(hl.PmenuSel.bg, 0x275879);
    assert.equal(hl.CurSearch.underline, true);
    assert.equal(hl.IncSearch.link, 'CurSearch');
    assert(!hl.Search.underline);
    for (const name of ['Visual', 'Search', 'CurSearch', 'PmenuSel']) {
      assert.equal(Boolean(hl[name].reverse), Boolean(process.env.NO_COLOR), name);
    }
    console.log('Tema de Neovim, selección, búsqueda y depuración OK');
    const activeTab = row(2);
    send('\x1bOP');
    await expect('> Árbol', 3000);
    assert.equal(row(2).slice(34), '•' + activeTab.slice(35));
    send('\x1b');
    await expect('> Editor', 3000);
    assert.equal(row(2), activeTab);
    // Click the sixth character and verify Neovim's local column after Esc.
    const column = row(3).indexOf('SECOND_LINE') + 6;
    assert(column > 33);
    const cell = '\x1b[<0;' + column + ';4';
    send(cell + 'M' + cell + 'm');
    await sleep(150);
    send(f7 + 'uniqueNeedle');
    await expect('Vista previa', 4000);
    await expect('alpha.txt:2', 4000);
    send('\x1b');
    await expect('> Editor', 3000);
    send(":call writefile([expand('%:t'),string(col('.'))], 'ui6-position')\r");
    const saved = join(root, 'ui6-position');
    await wait(
      'Esc conserva archivo y columna',
      () =>
        existsSync(saved) &&
        readFileSync(saved, 'utf8').trim().replaceAll('\r', '') === 'beta file.txt\n6',
      4000,
    );
    send(themeKey);
    await expect('Tema de color', 3000);
    if (process.env.NO_COLOR) await expect('NO_COLOR activo', 3000);
    send('j');
    await expect('>   Claro', 3000);
    send('\x1b');
    await expect('> Editor', 3000);
    assert(!existsSync(themeFile));
    await checkTheme(direct, 'cancel-theme', 'dark', 0x0c0f16);
    send(themeKey);
    await expect('Tema de color', 3000);
    send('j\r');
    await expect('> Editor', 3000);
    assert.equal(readFileSync(themeFile, 'utf8'), 'light');
    await checkTheme(direct, 'light-theme', 'light', 0xffffff);
    await direct.quit();
  } finally {
    await direct.dispose();
  }
  console.log('Inicio, ayuda contextual, Git, filtro de tareas y vista previa OK');
  await session(async (ui) => {
    const { send, expect, row } = ui;
    await expect('Abrir archivo', 5000);
    await checkTheme(ui, 'restored-theme', 'light', 0xffffff);
    send(themeKey);
    await expect('> • Claro', 3000);
    const y = Array.from({ length: 45 }, (_, i) => i).find((i) => row(i).includes('Alto contraste'));
    const high = '\x1b[<0;' + (row(y).indexOf('Alto contraste') + 1) + ';' + (y + 1);
    send(high + 'M' + high + 'm');
    await expect('> Editor', 3000);
    assert.equal(readFileSync(themeFile, 'utf8'), 'high-contrast');
    await checkTheme(ui, 'contrast-theme', 'dark', 0);
    send(themeKey);
    await expect('> • Alto contraste', 3000);
    send('j\r');
    await expect('> Editor', 3000);
    await checkTheme(ui, 'dark-theme', 'dark', 0x14161b);
    send(themeKey);
    await expect('> • VisualVim oscuro', 3000);
    send('j\r');
    await expect('> Editor', 3000);
    assert.equal(readFileSync(themeFile, 'utf8'), 'visual-studio');
    await checkTheme(ui, 'studio-theme', 'dark', 0x1e1e1e);
  });
  console.log('Temas, cancelación, ratón y persistencia OK');
  await session(async ({ send, expect, wait, row }) => {
    await expect('Debug');
    await expect('Depurar');
    await expect('Compilar');
    await expect('> Editor', 4000);
    for (const [key, label] of [
      ['\x1bOP', 'Árbol'],
      ['\x1bOS', 'Salida'],
      ['\x1b[17~', 'Tareas'],
      [null, 'Tareas'],
      [f2, 'Proyecto'],
      [f3, 'Búsqueda'],
    ]) {
      if (key === null) {
        // Git status can move the controls after the first frame.
        await wait('control de tareas',()=>row(44).includes('F6 Tareas'),4000);
        const x = row(44).indexOf('F6 Tareas') + 1;
        send(['M', 'm'].map(event => '\x1b[<0;' + x + ';45' + event).join(''));
      } else send(key);
      await expect('> ' + label, 4000);
      send('\x1b');
      await expect('> Editor', 4000);
    }
    send('\x1b[<0;3;1M\x1b[<0;3;1m');
    await expect('> Proyecto', 4000);
    await expect('Proyecto de inicio');
    send('jj\rj\r');
    await wait(
      'guardar preferencias',
      () =>
        existsSync(state) &&
        readdirSync(state).some(
          (name) =>
            name.endsWith('.json') &&
            JSON.parse(readFileSync(join(state, name), 'utf8')).configuration === 'Release',
        ),
      5000,
    );
    send('\x1b');
    await sleep(250);
  });
  const files = readdirSync(state).filter((s) => s.endsWith('.json'));
  assert.equal(files.length, 1);
  assert.deepEqual(JSON.parse(readFileSync(join(state, files[0]), 'utf8')), {
    project,
    profile: 'http',
    configuration: 'Release',
  });
  await session(async ({ send, expect, wait }) => {
    await expect('Release');
    send(f3 + 'beta');
    await expect('beta file.txt');
    send('\r');
    await expect('SECOND_LINE');
    send('Iedited_');
    await expect('INSERT');
    send('\x1b');
    await sleep(200);
    send('\x1bm');
    await expect('Documentos abiertos', 3000);
    send('\x1b[B\r');
    await wait('guardar desde Archivo', () => readFileSync(file, 'utf8').trim() === 'edited_SECOND_LINE');
    send(f7 + 'uniqueNeedle');
    await expect('alpha.txt:2');
    send('\r');
    await expect('FIRST_LINE');
    send(":call writefile([expand('%:t'),string(line('.'))], 'position')\r");
    const position = join(root, 'position');
    await wait(
      'posición de búsqueda',
      () =>
        existsSync(position) &&
        readFileSync(position, 'utf8').trim().replaceAll('\r', '') === 'alpha.txt\n2',
      5000,
    );
  });
  console.log('Selector, preferencias, búsqueda por archivo y texto, edición y guardado OK');
  writeFileSync(project, [
    '<Project Sdk="Microsoft.NET.Sdk.Web">',
    '  <ItemGroup>',
    '    <ProjectReference Include="../Shared/Shared.csproj" />',
    '    <PackageReference Include="Demo.Core" Version="2.1.0" />',
    '  </ItemGroup>',
    '</Project>',
  ].join('\n'));
  await session(async ({send, expect, row, wait}) => {
    await expect('[Dependencias] [NuGet]', 5000);
    const y = Array.from({length:45}, (_, i) => i).find(i => row(i).includes('[NuGet]'));
    const button = '\x1b[<0;' + (row(y).indexOf('Dependencias') + 1) + ';' + (y+1);
    send(button + 'M' + button + 'm');
    await expect('Shared.csproj', 4000);
    send('n');
    await expect('Demo.Core  2.1.0', 4000);
    send('\x1b');
    await expect('Solución · Tab', 4000);
    send('\r');
    await expect('▾ ◇ Backend', 4000);
    send('jn');
    await expect('Demo.Core  2.1.0', 4000);
    send('\r');
    await expect('> Backend.csproj', 4000);
    send(":call writefile([string(line('.'))], 'ref-position')\r");
    const pos = join(root, 'ref-position');
    await wait('línea de PackageReference', () => existsSync(pos) && readFileSync(pos,'utf8').trim()==='4', 4000);
  });
  console.log('Explorador, dependencias, NuGet y salto a la declaración OK');
  const names = [
    'Catalog.Application',
    'Catalog.Persistence',
    'Catalog.Operations',
    'Catalog.Integration',
    'Catalog.Background',
    'Catalog.Tests',
  ];
  for (const name of names) {
    const dir = join(root, name);
    mkdirSync(dir);
    writeFileSync(join(dir, name + '.csproj'), '<Project Sdk="Microsoft.NET.Sdk"/>');
    writeFileSync(join(dir, 'Program.cs'), '// ' + name + '\n');
  }
  writeFileSync(
    solution,
    '<Solution>' +
      names.map((n) => '<Project Path="' + n + '/' + n + '.csproj"/>').join('') +
      '</Solution>',
  );
  await session(async ({ send, expect, row, wait }) => {
    await expect('Solución · Tab');
    for (const name of names) {
      send(':edit ' + name + '/Program.cs\r');
      await expect('// ' + name, 4000);
    }
    await wait(
      'pestañas',
      () => row(2).includes('> Catalog.Tests/Program.cs') && row(2).includes('+'),
    );
    const click = (x) => send('\x1b[<0;' + x + ';3M\x1b[<0;' + x + ';3m');
    click(row(2).indexOf('+') + 1);
    await expect('Documentos abiertos (6)', 4000);
    await expect('Catalog.Application/Program.cs', 4000);
    send('k\r');
    await expect('// Catalog.Background', 4000);
    send('\x1bo');
    await expect('Documentos abiertos (6)', 4000);
    send('j\r');
    await expect('// Catalog.Tests', 4000);
    send('Ilocal_\x1b');
    await wait('modificado', () => row(2).includes('> * Catalog.Tests/Program.cs'), 5000);
    const disk = join(root, 'Catalog.Tests', 'Program.cs');
    writeFileSync(disk, '// EXTERNAL_ON_DISK\n');
    await expect('! Comparar', 5000);
    click(row(2).indexOf('Comparar') + 1);
    await expect('EXTERNAL_ON_DISK', 5000);
    send('q');
    await sleep(300);
    click(row(2).lastIndexOf('×') + 1);
    await expect('Guarda los cambios', 5000);
    assert(row(2).includes('> * Catalog.Tests/Program.cs'));
    assert.equal(readFileSync(disk, 'utf8'), '// EXTERNAL_ON_DISK\n');
    send(":call writefile(getline(1, '$'), 'local-copy')\r");
    await wait('contenido local', () => existsSync(join(root, 'local-copy')));
    assert.equal(readFileSync(join(root, 'local-copy'), 'utf8').trim(), 'local_// Catalog.Tests');
  });
  console.log('Documentos, desbordamiento, comparación y protección de cambios OK');
} finally {
  rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
}
