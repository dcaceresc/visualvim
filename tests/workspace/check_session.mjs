import assert from 'node:assert/strict';
import {mkdtempSync, mkdirSync, renameSync, writeFileSync, readFileSync, readdirSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const esc = '\x1b';
async function check(width,height,noColor) {
  const dir = mkdtempSync(join(tmpdir(),'vv-session-'));
  const a = join(dir,'a.txt'), b = join(dir,'b.txt');
  writeFileSync(a,'alpha\nsecond\nthird\n');
  writeFileSync(b,'bravo\n');
  const state = join(dir,'state','visualvim','sessions');
  const y = width >= 100 ? 2 : 1;
  let ui;
  try {
    ui = openEditor(dir,a,{width,height,noColor});
    await ui.expect('alpha',5000);
    ui.send(':edit b.txt\r');
    await ui.expect('bravo',4000);
    ui.send(esc+'o');
    await ui.expect('Documentos abiertos',4000);
    ui.send('p');
    await ui.expect('p Soltar',4000);
    ui.send(esc);
    await ui.expect(' NORMAL ',4000);
    ui.send(esc+'[6;5~');
    await ui.expect('alpha',4000);
    if (width >= 100) {
      ui.send(esc+'OP');
      await ui.expect('> Árbol',4000);
      ui.send(esc+'OP');
      await ui.wait('ocultar explorador',()=>ui.row(y).indexOf('◆ b.txt') < 10 && ui.row(y).includes('◆ b.txt'),4000);
    }
    ui.send('3G2l'+esc+'v');
    await ui.expect('> Grupo 2',4000);
    ui.send('ggIunsaved_'+esc);
    await ui.expect('unsaved_alpha',4000);
    ui.send(esc+'s');
    await ui.expect('> Grupo 3',4000);
    ui.send(esc+'b');
    await ui.expect('> Grupo 2',4000);
    await ui.quit();
    const file = join(state,readdirSync(state).find(f=>f.endsWith('.json')));
    const raw = readFileSync(file,'utf8');
    assert(!raw.includes('unsaved_'));
    const data = JSON.parse(raw);
    assert(!('bottom' in data));
    // Older sessions could persist the bottom dock as open.
    writeFileSync(file,JSON.stringify({...data,bottom:true}));
    assert.equal(data.tabs.length,2);
    assert.equal(data.tabs[0][2],true);
    assert.equal(data.views.layout[0],'row');
    if (width >= 100) assert.equal(data.tree,false);
    // Start the upgrade with a valid session in the old state directory.
    const legacy = join(dir,'state','visualvim-poc');
    mkdirSync(legacy);
    renameSync(state, join(legacy,'sessions'));
    writeFileSync(a,'new_alpha\nsecond\nthird\n');
    ui = openEditor(dir,dir,{width,height,noColor});
    await ui.wait('dos vistas restauradas',()=>ui.row(y+1).includes('> Grupo 2') &&
      ui.row(y+2).split('new_alpha').length===3,5000);
    await ui.expect('Grupo 3',4000);
    assert(!Array.from({length:height},(_,i)=>ui.row(i)).some(s=>s.includes('Salida')||s.includes('Terminal')));
    assert(!ui.row(y).includes('b.txt'));
    ui.send(esc+'b');
    await ui.wait('orden y fijación',()=>ui.row(y).includes('◆ b.txt') &&
      ui.row(y).indexOf('b.txt') < ui.row(y).indexOf('a.txt'),4000);
    if (width >= 100) assert(ui.row(y).indexOf('◆ b.txt') < 10);
    ui.send(':echo "pos=" . line(".") . "," . col(".")\r');
    await ui.expect('pos=3,3',4000);
    await ui.quit();
    ui = openEditor(dir,b,{width,height,noColor});
    await ui.wait('archivo solicitado en primer plano',()=>ui.row(y+1).includes('> Grupo 1') &&
      ui.row(y+2).includes('bravo') && ui.row(y+2).includes('new_alpha'),5000);
    await ui.quit();
    rmSync(a);
    ui = openEditor(dir,dir,{width,height,noColor});
    await ui.expect('bravo',5000);
    assert(!ui.row(y).includes('a.txt'));
    await ui.quit();
    writeFileSync(file,'{broken');
    ui = openEditor(dir,dir,{width,height,noColor});
    await ui.expect('Abrir archivo',5000);
    await ui.quit();
    console.log(width+'x'+height,'restauración, cursores, fijación y recuperación OK');
  } finally {
    await ui?.dispose();
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}
await Promise.all([check(145,45,''),check(80,24,'1')]);
