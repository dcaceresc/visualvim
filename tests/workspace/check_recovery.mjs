import assert from 'node:assert/strict';
import {existsSync, mkdtempSync, mkdirSync, renameSync, writeFileSync, readFileSync, readdirSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

// Neovim's native swap prompt is localized independently of the IDE.
process.env.LC_ALL = 'C';
const esc = '\x1b';
async function check(width,height,noColor) {
  const dir = mkdtempSync(join(tmpdir(),'vv-recovery-'));
  const src = join(dir,'original.txt');
  const state = join(dir,'state','visualvim','recovery');
  const copies = () => existsSync(state) ? readdirSync(state,{recursive:true})
    .filter(s=>s.endsWith('.json')).map(s=>join(state,s)) : [];
  const start = () => openEditor(dir,src,{width,height,noColor});
  // A dirty Neovim swap can precede the IDE's independent recovery dialog.
  // Preserve it and open the original read-only, as a user would after a crash.
  const reopen = async (label) => {
    ui = start();
    const visible = text => Array.from({length:height},(_,i)=>ui.row(i)).some(line=>line.includes(text));
    await ui.wait(label,()=>visible(label) || visible('-- More --') || visible('Read-Only'),5000);
    if (visible('-- More --')) {
      ui.send(' ');
      await ui.wait('aviso de intercambio',()=>visible('Read-Only'),4000);
    }
    if (visible('Read-Only')) ui.send('o');
    await ui.wait(label,()=>visible(label),5000);
  };
  writeFileSync(src,'base_line\n');
  let ui;
  try {
    ui = start();
    await ui.expect('base_line',5000);
    ui.send('Idraft_'+esc);
    await ui.wait('copia automática',()=>copies().length===1,5000);
    ui.send('Isecond_'+esc);
    await ui.expect('second_draft_base_line',4000);
    await ui.wait('segunda copia',()=>{
      try { return JSON.parse(readFileSync(copies()[0],'utf8')).lines[0]==='second_draft_base_line'; }
      catch { return false; }
    },5000);

    // Terminate this test's embedded Neovim without running VimLeavePre.
    ui.send(':lua os.exit(1)\r');
    assert.notEqual(await ui.exit,0);
    assert.equal(copies().length,1);
    assert.deepEqual(JSON.parse(readFileSync(copies()[0],'utf8')).lines,['second_draft_base_line']);
    const legacy = join(dir,'state','visualvim-poc');
    mkdirSync(legacy);
    renameSync(state,join(legacy,'recovery'));
    writeFileSync(src,'external_change\n');
    await reopen('Recuperación de documentos');
    ui.send('d');
    await ui.expect('¿Eliminar esta copia?',4000);
    ui.send(esc);
    await ui.expect('Enter Recuperar',4000);
    ui.send(esc);
    await ui.wait('original del disco',()=>ui.row(width>=100?3:2).includes('external_change') &&
      !ui.row(Math.floor((height-7)/2)).includes('Recuperación'),4000);
    await ui.quit();
    assert.equal(copies().length,1);
    await reopen('Recuperación de documentos');
    ui.send('\r');
    await ui.expect('second_draft_base_line',4000);
    ui.send(':saveas restored.txt\r');
    await ui.wait('guardar copia',()=>existsSync(join(dir,'restored.txt')) && copies().length===0,5000);
    assert.equal(readFileSync(join(dir,'restored.txt'),'utf8').trim(),'second_draft_base_line');
    assert.equal(readFileSync(src,'utf8'),'external_change\n');
    ui.send('Itemporary_'+esc);
    await ui.wait('nueva copia',()=>copies().length===1,5000);
    await ui.quit();
    assert.equal(copies().length,0);
    await reopen('external_change');
    ui.send(':enew\riuntitled_draft'+esc);
    await ui.wait('borrador sin nombre',()=>copies().length===1,5000);
    ui.send(':lua os.exit(1)\r');
    assert.notEqual(await ui.exit,0);
    await reopen('Recuperación de documentos');
    await ui.expect('Sin nombre',4000);
    ui.send('d');
    await ui.expect('¿Eliminar esta copia?',4000);
    ui.send('s');
    await ui.wait('descartar borrador',()=>copies().length===0,4000);
    await ui.quit();
    console.log(width+'x'+height,'interrupción, aplazar, recuperar, guardar y descartar OK');
  } finally {
    await ui?.dispose();
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}
await Promise.all([check(145,45,''),check(80,24,'1')]);
