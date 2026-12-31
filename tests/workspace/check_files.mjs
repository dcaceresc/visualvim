import assert from 'node:assert/strict';
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {setTimeout as sleep} from 'node:timers/promises';
import {openEditor} from '../support/terminal.mjs';

const dir=mkdtempSync(join(tmpdir(),'vv files-'));
const root=join(dir,'demo');
mkdirSync(root);
const a=join(root,'a.txt'), b=join(root,'b.txt'), copy=join(root,'copia ñ.txt');
writeFileSync(a,'first_line\n');
writeFileSync(b,'second_line\n');
const esc='\x1b', down=esc+'[B', menu=esc+'m', altF4=esc+'[1;3S';
// ConPTY does not forward CSI-u shortcuts. Use the corresponding File menu entries.
const shortcut=(letter,menuKeys,mask=6)=>process.platform==='win32'
  ? menu+menuKeys
  : esc+'['+letter.charCodeAt(0)+';'+mask+'u';
const saveAll=shortcut('s',down.repeat(4)+'\r');
const newProject=shortcut('n','\r\r');
const openFolder=shortcut('o',down+'\r'+down+'\r',8);
const openProject=shortcut('o',down+'\r\r');
process.env.VISUALVIM_TUI_FILES='1';
const ui=openEditor(dir,a,{width:120,height:30});
const {send,wait,row}=ui;
const visible=(label,ms=6000)=>wait(label,()=>Array.from({length:30},(_,i)=>row(i)).some(s=>s.includes(label)),ms);
const read=path=>readFileSync(path,'utf8').trim();
try{
  await visible('first_line');
  send('Ione_'+esc);
  await visible('one_first_line');
  send(altF4);
  await visible('Hay cambios sin guardar');
  send('\x0f');
  await visible('Archivo:');
  send('b.txt\r');
  await visible('second_line');
  send('Itwo_'+esc);
  await visible('two_second_line');
  send(saveAll);
  await wait('Guardar todo',()=>read(a)==='one_first_line' && read(b)==='two_second_line',5000);
  send(menu+down.repeat(3)+'\r');
  await visible('Nombre:');
  send('a.txt\r');
  await visible('¿Reemplazar');
  send(esc);
  await sleep(150);
  send(esc);
  await visible(' NORMAL ');
  assert.equal(read(a),'one_first_line');
  send(menu+down.repeat(3)+'\r');
  await visible('Nombre:');
  send('copia ñ.txt\r');
  await wait('Guardar como',()=>existsSync(copy) && read(copy)==='two_second_line',5000);
  await visible('copia ñ.txt');
  send('Inew_'+esc);
  await visible('new_two_second_line');
  send('\x13');
  await wait('Guardar',()=>read(copy)==='new_two_second_line',5000);
  assert.equal(read(b),'two_second_line');
  send(newProject);
  await visible('Nuevo proyecto o solución');
  send('DemoNuevo\r');
  await wait('plantilla',()=>existsSync(join(root,'DemoNuevo','DemoNuevo.csproj')),20000);
  await visible('Program.cs',15000);
  send(openFolder);
  await visible('Carpeta:');
  send('..\r');
  await visible('copia ñ.txt',15000);
  send(openProject);
  await visible('Abrir proyecto o solución');
  send('DemoNuevo/DemoNuevo.csproj\r');
  await visible('Program.cs',15000);
  send(menu+'\r\r');
  await visible('Nuevo proyecto o solución');
  send('\t\t\t');
  await visible('Solución vacía');
  send('EjemploSolucion\r');
  await visible('EjemploSolucion.sln',20000);
  send('iunnamed_text'+esc);
  await visible('unnamed_text');
  send(saveAll);
  await visible('Nombre:');
  send('nota.txt\r');
  const note=join(root,'DemoNuevo','EjemploSolucion','nota.txt');
  await wait('Guardar todo sin nombre',()=>existsSync(note) && read(note)==='unnamed_text',6000);
  send(menu+esc+'[F\r');
  await wait('Salir',async()=>Promise.race([ui.exit.then(code=>code===0),sleep(100,false)]),5000);
  console.log('Archivo · guardar, abrir, crear, cambiar de raíz y salir OK');
} catch(e) {
  console.error(Array.from({length:30},(_,i)=>row(i)).join('\n'));
  throw e;
} finally {
  await ui.dispose();
  rmSync(dir,{recursive:true,force:true,maxRetries:4});
}

// Exercise the native dialog protocol without displaying a desktop or touching user files.
if(process.platform==='linux'){
  const temp=mkdtempSync(join(tmpdir(),'vv dialog-'));
  const original=join(temp,'original.txt'), saved=join(temp,'guardado #2.txt');
  writeFileSync(original,'from_dialog\n');
  writeFileSync(join(temp,'zenity'),`#!/bin/sh
case "$*" in
  *--save*--confirm-overwrite*) printf '%s\\n' "$VV_TEST_SAVE";;
  *) exit 2;;
esac
`,{mode:0o755});
  delete process.env.VISUALVIM_TUI_FILES;
  process.env.DISPLAY=':0';
  process.env.PATH=temp+':'+process.env.PATH;
  process.env.VV_TEST_SAVE=saved;
  const dialog=openEditor(temp,original);
  try{
    await dialog.expect('from_dialog',5000);
    dialog.send(menu+down.repeat(3)+'\r');
    await dialog.wait('selector gráfico',()=>existsSync(saved) && read(saved)==='from_dialog',5000);
    await dialog.quit();
    console.log('Guardar como · selector del sistema simulado OK');
  } finally {
    await dialog.dispose();
    rmSync(temp,{recursive:true,force:true,maxRetries:4});
  }
}
