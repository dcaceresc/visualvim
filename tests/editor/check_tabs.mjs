// Use real Neovim buffers and SGR mouse events in a private workspace.
import assert from 'node:assert/strict';
import {mkdtempSync, writeFileSync, readFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const esc = '\x1b';
const mouse = (key, x, y, end = 'M') => esc + '[<' + key + ';' + (x+1) + ';' + (y+1) + end;
const click = (x,y,key=0) => mouse(key,x,y) + mouse(key,x,y,'m');

async function check(width, height, noColor) {
  const dir = mkdtempSync(join(tmpdir(),'vv-tabs-'));
  const files = ['one.txt','two.txt','three.txt','four.txt'];
  for (const file of files) writeFileSync(join(dir,file),'contents of ' + file + '\n');
  const ui = openEditor(dir,join(dir,files[0]),{width,height,noColor});
  const {send,expect,row,wait} = ui;
  const y = width >= 100 ? 2 : 1;
  const tabs = () => row(y);
  const tab = name => {
    const x = tabs().indexOf(name);
    assert(x >= 0, tabs());
    return x;
  };
  const button = label => {
    const r = Array.from({length:height}, (_,i)=>i).find(i=>row(i).includes(label));
    assert.notEqual(r,undefined,label);
    send(click(row(r).indexOf(label),r));
  };
  const order = names => wait('orden ' + names, () => {
    let index = -1;
    return names.every(name => {
      const next = tabs().indexOf(name);
      if (next <= index) return false;
      index = next;
      return true;
    });
  },4000);
  try {
    await expect('contents of one.txt',5000);
    for (const file of files.slice(1)) {
      send(':edit ' + file + '\r');
      await wait('abrir '+file,()=>tabs().includes('> '+file),4000);
    }
    await order(files);
    const start = tab('one.txt'), end = tab('three.txt');
    send(mouse(0,start,y) + mouse(32,end,y) + mouse(0,end,y,'m'));
    await order(['two.txt','three.txt','one.txt','four.txt']);
    assert(tabs().includes('> four.txt'));
    send(click(tab('one.txt'),y,2));
    await expect('Documentos abiertos (4)',4000);
    // Repeating Alt+O must not invoke the unmodified "o" bulk action.
    send(esc+'o' + esc+'[H');
    await wait('atajo modificado',()=>Array.from({length:height},(_,i)=>row(i)).some(s=>/> +two\.txt/.test(s)),3000);
    send('jj');
    await wait('seleccionar uno',()=>Array.from({length:height},(_,i)=>row(i)).some(s=>/> +one\.txt/.test(s)),3000);
    button('p Fijar');
    await expect('p Soltar',4000);
    send(esc);
    await expect(' NORMAL ',4000);
    await order(['◆ one.txt','two.txt','three.txt','four.txt']);
    send('Ilocal_' + esc);
    await wait('sin guardar',()=>tabs().includes('> * four.txt'),4000);
    await order(['◆ one.txt','two.txt','three.txt','four.txt']);
    send(esc+'o');
    await expect('Documentos abiertos (4)',4000);
    send(esc+'[D');
    await order(['◆ one.txt','two.txt','four.txt','three.txt']);
    send('j');
    await wait('seleccionar tres',()=>Array.from({length:height},(_,i)=>row(i)).some(s=>/> +three\.txt/.test(s)),3000);
    button('o Cerrar otras');
    await wait('cerrar otras',()=>!tabs().includes('two.txt') && tabs().includes('> * four.txt'),4000);
    await order(['◆ one.txt','four.txt','three.txt']);
    send(esc+'o');
    await expect('Documentos abiertos (3)',4000);
    send('a');
    await wait('conservar fijadas y cambios',()=>!tabs().includes('three.txt') && tabs().includes('◆ one.txt') && tabs().includes('> * four.txt'),4000);
    assert(row(y+1).includes('local_contents of four.txt'));
    assert.equal(readFileSync(join(dir,'four.txt'),'utf8'),'contents of four.txt\n');
    await ui.quit();
    console.log(width+'x'+height,noColor?'NO_COLOR':'RGB','orden, fijación y cierre seguro OK');
  } finally {
    await ui.dispose();
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}

await Promise.all([check(145,45,''), check(80,24,'1')]);
