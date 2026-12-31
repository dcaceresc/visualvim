// No project file: this exercises local completion even on machines with Roslyn.
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { openEditor } from '../support/terminal.mjs';

async function check(width, height, noColor) {
  const folder = mkdtempSync(join(tmpdir(), 'VisualVim-UI16-'));
  const file = join(folder, 'Program.cs');
  const report = join(folder, 'syntax.txt');
  const lines = [
    'void UpdateInventory() {}',
    'void UpdateStock() {}',
    '// UpdateInventory()',
    'var label = "UpdateStock()";',
    'UpdateInventory();',
    'AddSingleton<OrderService>();',
    'await service.ProcessOrderAsync(order);',
    '// AddSingleton<OrderService>();',
    'var text = "AddSingleton<OrderService>()";',
    'if (result is null) return;',
    'Up',
  ];
  writeFileSync(file, lines.join('\n') + '\n');
  const ui = openEditor(folder, file, { width, height, noColor });
  const { send, expect, wait, row } = ui;
  try {
    await expect('Program.cs [C#]', 6000);
    const probes = [[5,1], [3,5], [4,15], [6,1], [6,14], [7,1], [7,15], [8,4], [9,13], [10,15], [10,21]];
    const groups = probes.map(([r,c]) => 'hl(' + r + ',' + c + ')').join(',');
    send(":lua local function hl(r,c) return vim.fn.synIDattr(vim.fn.synIDtrans(vim.fn.synID(r,c,1)),'name') end; vim.fn.writefile({" + groups + "},'syntax.txt')\r");
    await wait('resaltado C#', () => existsSync(report) && readFileSync(report).length, 4000);
    assert.deepEqual(readFileSync(report,'utf8').trim().split(/\r?\n/), [
      'Function', 'Comment', 'String', 'Function', 'Type', 'Conditional', 'Function', 'Comment', 'String', 'Keyword', 'Conditional',
    ]);
    send('GAd');
    await expect('local', 4000);
    await wait('marca de edición durante el completado', () =>
      row(width>=100?2:1).includes('* Program.cs [C#]'), 4000);
    const popup = () => Array.from({length:height}, (_, y) => row(y)).filter(s => s.includes('local'));
    assert(popup().some(s => s.includes('◇') && s.includes('UpdateInventory')));
    assert(popup().some(s => s.includes('UpdateStock')));
    send('\x05');
    await wait('cancelar', () => !popup().length, 3000);
    send('\x1b/');
    await expect('local', 4000);
    send('\x0e\x0e\x10\r');
    await wait('aceptar', () => !popup().length, 3000);
    send('();\x1b');
    await expect('UpdateInventory();', 4000);
    send(':w\r');
    lines[lines.length - 1] = 'UpdateInventory();';
    await wait('inserción exacta', () => readFileSync(file,'utf8').replaceAll('\r','') === lines.join('\n') + '\n', 4000);
    send('\x10');
    await expect('F3 Archivos', 4000);
    send('\x1b');
    await expect(' NORMAL ', 4000);
    await ui.quit();
    console.log(width + 'x' + height, noColor ? 'NO_COLOR' : 'RGB', 'C#, pestaña y sugerencias OK');
  } finally {
    await ui.dispose();
    rmSync(folder, {recursive:true, force:true, maxRetries:5});
  }
}

await check(145, 45, '');
await check(80, 24, '1');
await check(52, 12, '1');
