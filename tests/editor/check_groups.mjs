// Exercise the native Neovim windows, shared edits and group-local tab strip.
import assert from 'node:assert/strict';
import {mkdtempSync, writeFileSync, readFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const esc = '\x1b';
async function check(width,height,noColor) {
  const dir = mkdtempSync(join(tmpdir(),'vv-groups-'));
  const first = join(dir,'first.txt');
  writeFileSync(first,'alpha_line\nsecond_line\n');
  writeFileSync(join(dir,'other.txt'),'beta_line\n');
  writeFileSync(join(dir,'third.txt'),'gamma_line\n');
  const ui = openEditor(dir,first,{width,height,noColor});
  const {send,expect,row,wait} = ui;
  const y = width >= 100 ? 2 : 1;
  const tabs = () => row(y);
  const body = () => Array.from({length:height-y-2},(_,i)=>row(y+i+1)).join('\n');
  const until = (label, test) => wait(label, test, 5000);
  const click = (x,y) => {
    assert(x >= 0);
    const point = esc + '[<0;' + (x+1) + ';' + (y+1);
    send(point+'M'+point+'m');
  };
  try {
    await expect('alpha_line',6000);
    send(':edit other.txt\r');
    await until('dos documentos',()=>tabs().includes('> other.txt') && tabs().includes('first.txt'));
    if (width >= 100) {
      click(row(0).indexOf('Ventana'),0);
      await expect('Dividir verticalmente',3000);
      click(row(2).indexOf('Dividir verticalmente'),2);
    } else send(esc+'v');
    await until('división vertical',()=>row(y+1).includes('> Grupo 2') && row(y+2).split('beta_line').length===3);
    assert(!tabs().includes('first.txt'));
    send('Ishared_'+esc);
    await until('cambios compartidos',()=>row(y+2).split('shared_beta_line').length===3 && tabs().includes('* other.txt'));
    send(':edit third.txt\r');
    await until('dos archivos visibles',()=>row(y+2).includes('shared_beta_line') && row(y+2).includes('gamma_line'));
    await until('pestañas del segundo grupo',()=>tabs().includes('> third.txt') && !tabs().includes('first.txt'));
    send(esc+'o');
    await until('documento de otro grupo',()=>/↗ +first\.txt/.test(body()));
    send(esc+'[H\r');
    await until('incorporar al segundo grupo',()=>tabs().includes('> first.txt') && row(y+2).includes('alpha_line'));
    send(esc+'[5;5~');
    await until('volver al tercer archivo',()=>tabs().includes('> third.txt') && row(y+2).includes('gamma_line'));
    send(esc+'o');
    await expect('Documentos abiertos (3)',4000);
    send('o');
    await until('cierre múltiple respeta pestañas compartidas',()=>!body().includes('Documentos abiertos') && tabs().includes('first.txt') && tabs().includes('* other.txt') && row(y+2).includes('gamma_line'));
    click(row(y+2).indexOf('shared_beta_line'),y+2);
    await until('clic en grupo izquierdo',()=>row(y+1).includes('> Grupo 1') && tabs().includes('first.txt') && !tabs().includes('third.txt'));
    send(esc+'[5;5~');
    await until('pestaña anterior local',()=>tabs().includes('> first.txt') && row(y+2).includes('alpha_line') && row(y+2).includes('gamma_line'));
    send(esc+'w');
    await until('grupo siguiente',()=>row(y+1).includes('> Grupo 2') && tabs().includes('> third.txt'));
    send(esc+'s');
    await until('división horizontal',()=>body().includes('> Grupo 3') && body().split('gamma_line').length===3);
    send(esc+'=');
    send(esc+'b');
    await until('grupo anterior',()=>body().includes('> Grupo 2'));
    send(esc+'q');
    await until('cerrar una vista',()=>!body().includes('Grupo 3') && body().includes('Grupo 2'));
    send(esc+'q');
    await until('reunir documentos',()=>!body().includes('Grupo 1') && tabs().includes('first.txt') && tabs().includes('* other.txt') && tabs().includes('third.txt'));
    send(esc+'q');
    await expect('Solo hay un grupo',3000);
    click(tabs().indexOf('other.txt'),y);
    await until('edición sigue disponible',()=>row(y+1).includes('shared_beta_line'));
    assert.equal(readFileSync(join(dir,'other.txt'),'utf8'),'beta_line\n');
    await ui.quit();
    console.log(width+'x'+height,noColor?'NO_COLOR':'RGB','grupos, edición compartida y cierre sin pérdida OK');
  } finally {
    await ui.dispose();
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}

await Promise.all([check(145,45,''),check(80,24,'1')]);
