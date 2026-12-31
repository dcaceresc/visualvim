import assert from 'node:assert/strict';
import {mkdtempSync, writeFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const esc = '\x1b';
const mouse = (x,y,code=0,end='M') => esc+'[<'+code+';'+(x+1)+';'+(y+1)+end;
const click = (x,y) => mouse(x,y)+mouse(x,y,0,'m');

async function check(noColor) {
  const dir = mkdtempSync(join(tmpdir(),'vv-map-'));
  const src = join(dir,'long.txt');
  writeFileSync(src,Array.from({length:1000},(_,i)=>'line_'+(i+1)+'_').join('\n'));
  writeFileSync(join(dir,'short.txt'),'first_line\nlast_line\n');
  writeFileSync(join(dir,'empty.txt'),'');
  let height=45;
  const ui = openEditor(dir,src,{width:145,height,noColor});
  const {send,row} = ui;
  const lines = () => Array.from({length:height},(_,i)=>row(i));
  const wait = (label,test) => ui.wait(label,test,4500);
  const locate = async () => {
    await wait('inicio visible',()=>lines().some(s=>s.includes('line_1_') && s.includes('█')));
    const top=lines().findIndex(s=>s.includes('line_1_') && s.includes('█'));
    const x=row(top).lastIndexOf('█');
    let bottom=top;
    while(bottom+1<height && /[│█]/.test(row(bottom+1)[x])) bottom++;
    assert(bottom-top>5);
    return {x,top,bottom};
  };
  try {
    for(const [w,h] of [[145,45],[88,25]]) {
      if(h!==height) {height=h;ui.resize(w,h);}
      const {x,top,bottom}=await locate();
      const mid=Math.round((top+bottom)/2);
      send(click(x,bottom));
      await wait('final',()=>row(bottom)[x]==='█' && lines().some(s=>s.includes('line_1000_')));
      send(mouse(x,top)+mouse(x,mid,32)+mouse(x,mid,0,'m'));
      const target=1+Math.round(999*(mid-top)/(bottom-top));
      await wait('centro',()=>row(mid)[x]==='█' && lines().some(s=>s.includes('line_'+target+'_')));
      send(click(x,top));
      await wait('volver al inicio',()=>row(top)[x]==='█' && row(top).includes('line_1_'));
    }
    height=12;
    ui.resize(52,height);
    await wait('prioridad al texto',()=>lines().some(s=>s.includes('line_1_')) && !lines().some(s=>s.includes('█')));
    height=25;
    ui.resize(88,height);
    const {x,top,bottom}=await locate();
    const marks = () => lines().slice(top,bottom+1).map(s=>s[x]).join('');
    send(':lua ns=vim.api.nvim_create_namespace("map_test");vim.diagnostic.set(ns,0,{{lnum=300,col=0,message="err",severity=1},{lnum=700,col=0,message="warn",severity=2}})\r');
    await wait('diagnósticos',()=>/E.*W/.test(marks()));
    send(':lua vim.diagnostic.reset(ns,0)\r');
    await wait('diagnósticos retirados',()=>!/[EW]/.test(marks()));
    send(click(0,top));
    await wait('punto desde el margen',()=>row(top)[x]==='●');
    send(esc+'[20~');
    await wait('retirar con F9',()=>row(top)[x]==='█');
    send('50%');
    await wait('teclado',()=>lines().some(s=>s.includes('line_500_')));
    send(esc+'[20~');
    await wait('F9',()=>marks().includes('●'));
    send(esc+'[20~');
    await wait('retirar F9',()=>!marks().includes('●'));
    send('gg'+esc+'v');
    await wait('dos grupos',()=>lines().some(s=>s.includes('> Grupo 2')));
    send(esc+'b');
    await wait('grupo izquierdo',()=>lines().some(s=>s.includes('> Grupo 1')));
    const left=await locate();
    assert(left.x<x);
    send(click(left.x,left.bottom));
    await wait('vistas independientes',()=>lines().some(s=>s.includes('line_1000_')) && lines().some(s=>s.includes('line_1_')));
    send(click(row(left.top).lastIndexOf('line_1_'),left.top));
    await wait('clic en texto derecho',()=>lines().some(s=>s.includes('> Grupo 2')));
    send(':edit short.txt\r');
    await wait('corto',()=>lines().some(s=>s.includes('last_line')) && row(left.bottom)[x]==='█');
    send(click(x,left.bottom)+'A_OK'+esc);
    await ui.expect('last_line_OK',4000);
    send(':edit! empty.txt\r');
    await ui.expect('empty.txt',4000);
    send(click(x,left.bottom)+'iempty_OK'+esc);
    await ui.expect('empty_OK',4000);
    send(esc+',');
    await ui.expect('Buscar opciones',4000);
    send('mapa de codigo');
    await ui.expect('Mapa de código',4000);
    send(esc+'[C'+'\r');
    await wait('mapa desactivado',()=>lines().some(s=>s.includes('empty_OK')) && !lines().some(s=>s.includes('█')));
    await ui.quit();
    console.log(noColor?'NO_COLOR':'RGB','UI-30 OK');
  } finally {
    await ui.dispose();
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}
await Promise.all([check(''),check('1')]);
