// Cross-platform regression checks against the real executable in ConPTY or a Unix PTY.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { openEditor, root as repo } from '../support/terminal.mjs';

const esc = '\x1b';
const capture = process.argv.includes('--capture');
const sizes = [[52, 12], [80, 24], [100, 30], [140, 40], [164, 38]];
const themes = [
  ['Visual Studio TUI', '39;88;121'],
  ['Claro', '0;89;157'],
  ['Alto contraste', '102;237;255'],
  ['VisualVim oscuro', '143;212;241'],
  ['Visual Studio oscuro', '61;61;61'],
];

async function check(width, height, mono) {
  const folder = mkdtempSync(join(tmpdir(), 'VisualVim-UI-'));
  const root = join(folder, 'Prueba');
  let ui;
  try {
    mkdirSync(root);
    writeFileSync(join(root, 'código.txt'), 'visible_UI11\n');
    ui = openEditor(folder, root, { width, height, noColor: mono ? '1' : '' });
    const { send, expect, row, wait, raw } = ui;
    const lines = () => Array.from({ length: height }, (_, y) => row(y));
    const focus = (name) => wait('foco ' + name, () => row(height - 1).startsWith(name === 'Editor' ? ' NORMAL ' : ' > ' + name + ' '), 4000);
    await expect('Abrir archivo', 6000);
    await focus('Editor');
    await wait('posición de Neovim', () => row(height - 1).includes('Ln 1, Col 1'), 4000);
    assert(!/Conectado|●|F[13467] |Alt\+/.test(row(height-1)));
    if (width >= 100) {
      assert(!/VisualVim|> Editor/.test(row(height - 1)));
      assert(!/Alt\+Z|Restaurar/.test(row(2)));
    }
    const click = (x, y) => {
      const point = esc + '[<0;' + (x + 1) + ';' + (y + 1);
      send(point + 'M' + point + 'm');
    };
    assert(row(0).includes('Ctrl+P'));
    const compact = width < 100;
    click(row(0).indexOf(compact ? 'Menú' : 'Archivo'), 0);
    await focus('Menú');
    if (compact) {
      await expect('Archivo', 3000);
      click(row(2).indexOf('Archivo'), 2);
    }
    await expect('Guardar como…', 3000);
    const rightEdge = row(4).indexOf('Ctrl+S') + 6;
    assert(rightEdge > 6);
    assert.equal(row(6).indexOf('Ctrl+Mayús+S') + 'Ctrl+Mayús+S'.length, rightEdge);
    send(esc + '[F');
    await expect('> Salir', 3000);
    send(esc + '[H');
    await expect('> Nuevo', 3000);
    send('\r');
    await expect('Ctrl+Mayús+N', 3000);
    send(esc + '[D');
    await expect('> Nuevo', 3000);
    click(row(3).indexOf('Abrir'),3);
    await expect('Ctrl+Mayús+Alt+O',3000);
    send(esc+'[D');
    await expect('> Abrir',3000);
    send(esc + '[C');
    await expect('Editar ·', 3000);
    send(esc);
    await focus('Editor');
    send('\x10');
    await focus('Búsqueda');
    send('digo');
    await wait('consulta visible en la barra', () => row(0).includes('digo▏'), 3000);
    assert(row(2).includes('> F3 Archivos'));
    click(row(2).indexOf('F7 Texto'), 2);
    await wait('modo texto', () => row(2).includes('> F7 Texto') && row(2).includes('digo▏'), 3000);
    await expect('Sin resultados', 4000);
    send(esc + 'OR');
    await wait('modo archivos', () => row(2).includes('> F3 Archivos') && row(3).includes('código.txt'), 4000);
    send('\x15');
    await wait('limpiar consulta', () => row(2).includes('> ▏'), 3000);
    click(row(2).lastIndexOf('×'), 2);
    await focus('Editor');
    click(row(0).indexOf('Ctrl+P'), 0);
    await focus('Búsqueda');
    send(esc);
    await focus('Editor');
    const dock = width >= 100 ? Math.max(24, Math.floor(width * 0.23)) : 0;
    const bottom = height - 1 - Math.floor(height / 4);
    const inset = Number(dock > 0 && height >= 24);
    const tabs = row(1 + inset);
    assert.equal(tabs.indexOf('> Inicio'), dock + inset);
    assert.equal(tabs.includes('Explorador'), dock > 0);
    assert(!lines().some(s=>s.includes('Salida') || s.includes('Terminal')));
    if (inset && !mono) assert(raw().includes('38;2;164;138;232'));
    send(esc+'OS');
    await focus('Salida');
    assert(row(bottom + inset).includes('Salida'));
    assert(!lines().some(s=>s.includes('Terminal')));
    send(esc);
    await focus('Editor');
    if (dock) {
      assert(tabs.slice(0, dock).includes('Explorador'));
      if (inset) {
        const gap = width >= 120 ? ' ' : '';
        assert.equal(row(1).slice(0, dock), '╭' + '─'.repeat(dock - 2 - gap.length) + '╮' + gap);
        assert.equal(row(1)[dock], '╭');
        assert.equal(row(bottom-1).slice(dock), '╰' + '─'.repeat(width - dock - 2) + '╯');
        assert.equal(row(bottom),'╭'+'─'.repeat(width-2)+'╮');
      }
    }
    send(esc + 'OP');
    await focus('Árbol');
    await expect('> Explorador', 4000);
    if (width === 80) {
      // A floating tree used to leave the covered part of the F3 link clickable.
      const y = lines().findIndex((line) => line.includes('Abrir archivo'));
      assert(y >= 0);
      const cell = esc + '[<0;56;' + (y + 1);
      send(cell + 'M' + cell + 'm' + esc + 'h');
      await expect('Ayuda · Árbol', 4000);
      send(esc);
      await focus('Árbol');
    }
    send(esc);
    await focus('Editor');
    for (const [i, [name, rgb]] of themes.entries()) {
      send(esc + 't');
      await expect('Tema de color', 4000);
      if (i) send('j');
      await expect((i ? '>   ' : '> • ') + name, 4000);
      await focus('Tema');
      if (mono) {
        assert(lines().some((line) => line.includes('NO_COLOR activo')));
        assert(!/(?:38|48);2;/.test(raw()));
      } else {
        await wait('selección RGB ' + name, () => new RegExp('48;2;' + rgb + '[;m]').test(raw()), 4000);
      }
      send('\r');
      await focus('Editor');
      send(esc + '[17~');
      await expect('Tareas .NET', 4000);
      await focus('Tareas');
      send('/' + 'x'.repeat(60) + 'fin');
      await expect('fin▏', 4000);
      await expect('Sin coincidencias', 4000);
      assert(!lines().some((line) => line.includes('Enter ejecutar')));
      send(esc);
      await expect('Tareas .NET', 4000);
      send(esc);
      await focus('Editor');
      send(esc + 'OR');
      await focus('Búsqueda');
      send(esc + '[200~' + 'x'.repeat(150) + 'final' + esc + '[201~');
      await expect('final▏', 5000);
      await expect('Sin resultados', 5000);
      assert(!lines().some((line) => line.includes('Enter abrir')));
      send(esc);
      await focus('Editor');
      send(esc + '[18~visible_UI11');
      await expect('código.txt:1', 5000);
      if (width >= 88) await expect('Vista previa', 5000);
      else assert(!lines().some((line) => line.includes('Vista previa')));
      if (i === themes.length - 1) {
        click(row(3).indexOf('código.txt:1'), 3);
        await expect('> código.txt', 5000);
      } else {
        send(esc);
      }
      await focus('Editor');
    }
    await ui.quit();
    console.log(process.platform, width + 'x' + height, mono ? 'NO_COLOR' : 'RGB', 'OK');
  } finally {
    await ui?.dispose();
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  }
}

async function resizeSession(mono) {
  const folder = mkdtempSync(join(tmpdir(), 'VisualVim-resize-'));
  mkdirSync(join(folder, 'Demo'));
  const file = join(folder, 'Demo', 'Program.cs');
  writeFileSync(file, 'class Demo {}\n');
  const ui = openEditor(folder, file, { width: 164, height: 38, noColor: mono ? '1' : '' });
  const { wait, row, send, resize } = ui;
  try {
    await ui.expect('class Demo', 6000);
    for (const [key, mode] of [['i','INSERT'], ['v','VISUAL'], ['R','REPLACE'], [':','COMMAND']]) {
      send(key);
      await wait(mode, () => row(37).startsWith(' ' + mode + ' '), 4000);
      send(esc);
      await wait('NORMAL', () => row(37).startsWith(' NORMAL '), 4000);
    }
    // Treat rapid clicks on the same buffer position as individual clicks.
    send(':set mousetime=0\r');
    send('A // persist\x1b');
    await wait('buffer modificado', () => row(3).includes('Clase  Demo') &&
      row(4).includes('// persist') && row(37).includes('NORMAL'), 4000);
    assert(!row(29).includes('Salida'));
    send(esc+'OS');
    await ui.expect('> Salida',4000);
    send(esc);
    await ui.expect(' NORMAL ',4000);
    for (const [w, h] of [[140, 40], [100, 30], [100, 23], [100, 24], [99, 24], [80, 24], [52, 12], [120, 36], [164, 38]]) {
      resize(w, h);
      const dock = w >= 100;
      const framed = dock && h >= 24;
      const tab = framed ? 2 : 1;
      const bottom = h - 1 - Math.floor(h / 4);
      await wait('redimensionar ' + w + 'x' + h, () =>
        row(h - 1).startsWith(' NORMAL ') &&
        row(tab).includes('Program.cs') && row(tab + 1).includes('Clase  Demo') &&
        row(tab + 2).includes('// persist') &&
        row(bottom + Number(framed)).includes('Salida'), 6000);
      assert.equal(row(tab).includes('Explorador'), dock);
      assert.equal(row(1).startsWith('╭'), framed);
      assert(!row(bottom + Number(framed)).includes('Terminal'));
      if (framed) assert(row(1).includes(w >= 120 ? '╮ ╭' : '╮╭'));
      // Click the same character after every resize, starting from another column.
      send('$');
      await wait('fin de línea', () => /Ln 1, Col 24 | 1:24 /.test(row(h - 1)), 4000);
      const x = row(tab + 2).indexOf('Demo');
      assert(x > 0);
      const click = esc + '[<0;' + (x + 1) + ';' + (tab + 3);
      send(click + 'M' + click + 'm');
      await wait('clic en Demo ' + w + 'x' + h, () => /Ln 1, Col 7 | 1:7 /.test(row(h - 1)), 4000);
      if (capture && !mono && sizes.some(([x, y]) => w === x && h === y)) {
        const dest = join(repo, 'target', 'ui-34', process.platform);
        mkdirSync(dest, { recursive: true });
        const lines = Array.from({ length: h }, (_, i) => row(i).trimEnd());
        assert(lines[0].includes('Ctrl+P'), 'incomplete header after resize');
        assert(!lines.some(line => /(?:38|48);2;\d+;/.test(line)), 'incomplete color sequence');
        writeFileSync(join(dest, w + 'x' + h + '.txt'), lines.join('\n') + '\n');
      }
    }
    const button = row(0).indexOf('Ctrl+P') + 1;
    assert(button > 0);
    const point = esc + '[<0;' + button + ';1';
    send(point + 'M' + point + 'm');
    await ui.expect('> Búsqueda', 4000);
    send(esc);
    await ui.expect(' NORMAL ', 4000);
    await ui.quit();
    console.log(process.platform, 'resize 164x38 → 52x12 → 164x38', mono ? 'NO_COLOR' : 'RGB', 'OK');
  } finally {
    await ui.dispose();
    rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
  }
}

await Promise.all([resizeSession(false), resizeSession(true)]);
if (!capture) {
  for (const [width, height] of sizes) {
    await Promise.all([check(width, height, false), check(width, height, true)]);
  }
}
