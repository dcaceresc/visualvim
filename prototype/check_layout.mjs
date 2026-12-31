// Exercise real mouse capture and persistence without touching the user's preferences.
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { openEditor } from './test_terminal.mjs';

const esc = '\x1b';
const mouse = (button, x, y, end = 'M') => esc + '[<' + button + ';' + (x+1) + ';' + (y+1) + end;
const drag = (x, y, toX, toY) => mouse(0,x,y) + mouse(32,toX,toY) + mouse(0,toX,toY,'m');
const click = (x,y) => mouse(0,x,y) + mouse(0,x,y,'m');

async function check(noColor) {
  const folder = mkdtempSync(join(tmpdir(), 'vv-layout-'));
  const file = join(folder,'demo.txt');
  const state = join(folder,'state','visualvim-poc','layout.json');
  writeFileSync(file, 'resize_active_document\n');
  let ui;
  try {
    for (const pass of [1,2,3,4]) {
      ui = openEditor(folder,file,{width:140,height:40,noColor});
      const { row, send, wait, expect } = ui;
      const geometry = (tree, bottom) => wait('paneles ' + [tree,bottom], () =>
        row(1)[tree] === '╭' && row(2).indexOf('> demo.txt') === tree+1 &&
        row(bottom)==='╭'+'─'.repeat(138)+'╮' && row(bottom+1).includes('Salida') &&
        row(39).startsWith(' NORMAL '), 5000);
      await expect('resize_active_document', 6000);
      const choose = async label => {
        send(click(row(0).indexOf(' Ver ')+1,0));
        await expect(label,4000);
        const y = Array.from({length:40}, (_,i)=>i).find(i=>row(i).includes(label));
        send(click(row(y).indexOf(label),y));
        await wait('cerrar menú', () => !row(39).includes('> Menú'), 4000);
      };
      const hidden = () => !row(2).includes('Explorador') && !row(26).includes('Salida');
      assert(!Array.from({length:40},(_,i)=>row(i)).some(s=>s.includes('Salida') || s.includes('Terminal')));
      if(pass!==3){
        await choose('Salida');
        await wait('enfocar salida',()=>row(39).includes('> Salida'),4000);
        send(esc);
      }
      if (pass === 1) {
        await geometry(32,29);
        send(mouse(35,31,8));
        await wait('indicador horizontal', () => row(15).includes('↔'), 4000);
        send(mouse(0,31,8) + mouse(32,41,8));
        await wait('arrastre en vivo', () => row(2).indexOf('> demo.txt') === 43, 4000);
        assert(!existsSync(state));
        send(esc);
        await geometry(32,29);
        send(mouse(0,41,8,'m') + drag(31,8,41,8));
        await geometry(42,29);
        send(drag(60,29,60,25));
        await geometry(42,25);
        assert(!('output' in JSON.parse(readFileSync(state,'utf8'))));
        const saved = readFileSync(state,'utf8');
        ui.resize(160,48);
        await wait('proporciones en una ventana mayor', () =>
          row(2).indexOf('> demo.txt') === 49 && row(31)[0] === '╭' &&
          row(32).includes('Salida') && row(47).includes(' NORMAL '), 5000);
        ui.resize(80,20);
        await wait('vista compacta', () => row(19).includes(' NORMAL ') && row(1).includes('demo.txt'), 5000);
        ui.resize(140,40);
        await geometry(42,25);
        assert.equal(readFileSync(state,'utf8'),saved);
      } else if (pass === 2) {
        await geometry(42,25);
        await choose('Explorador a la derecha');
        await wait('acoplar', () => row(1)[98] === '╭' && row(26).includes('Salida'),4000);
        send(drag(98,8,103,8));
        await wait('mover borde derecho', () => row(1)[103] === '╭',4000);
        send(esc+'z');
        await wait('maximizar', () => hidden() && !row(2).includes('Restaurar'),4000);
        await choose('Restaurar editor');
        await wait('restaurar', () => row(1)[103] === '╭' && row(25)[0] === '╭',4000);
        send(click(row(2).lastIndexOf('◆'),2));
        await wait('ocultar árbol', () => !row(2).includes('Explorador'),4000);
        send(click(row(26).indexOf('◆'),26));
        await wait('ocultar panel', hidden,4000);
        send(esc+'z');
        await choose('Restaurar editor');
      } else if (pass === 3) {
        await wait('preferencias de acoplamiento', () => hidden() && !row(2).includes('Alt+Z'),4000);
        send(esc+'OP');
        await wait('explorador temporal', () => row(1)[103] === '╭' && row(2).includes('◇'),4000);
        send(esc);
        await wait('ocultación automática', hidden,4000);
        send(esc+'OS');
        await wait('salida temporal', () => row(25)[0] === '╭' && row(26).includes('Salida'),4000);
        send(click(row(26).indexOf('◇'),26));
        send(esc);
        await wait('salida fija', () => row(39).includes(' NORMAL ') && row(26).includes('◆'),4000);
        await choose('Restablecer distribución');
        await wait('restablecer sin panel inferior',()=>row(1)[32]==='╭' && !row(26).includes('Salida'),4000);
      } else {
        await geometry(32,29);
      }
      await ui.quit();
      await ui.dispose();
      ui = undefined;
    }
    console.log(process.platform, noColor ? 'NO_COLOR' : 'RGB', 'arrastre, acoplamiento, maximización, ocultación y persistencia OK');
  } finally {
    await ui?.dispose();
    rmSync(folder,{recursive:true,force:true,maxRetries:5});
  }
}
await Promise.all([check(''),check('1')]);
