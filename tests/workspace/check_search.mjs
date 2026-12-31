// One selector, all four modes. --roslyn requires the real language server.
import assert from 'node:assert/strict';
import {mkdtempSync, writeFileSync} from 'node:fs';
import {rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const esc='\x1b', files='\x10', clear='\x15', back=esc+'[Z';
const roslyn=process.argv.includes('--roslyn');
async function check(width,height,noColor) {
  const dir=mkdtempSync(join(tmpdir(),'vv-search-'));
  const start=join(dir,'start.txt');
  writeFileSync(start,'initial_text\n');
  writeFileSync(join(dir,'Account.cs'),[
    'namespace Demo {',
    '  public class Account {',
    '    public void Save() {}',
    '  }',
    '  public class Order {',
    '    public void Save() {}',
    '  }',
    '}',
  ].join('\n'));
  if(roslyn) {
    writeFileSync(join(dir,'Demo.csproj'),'<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>');
    writeFileSync(join(dir,'NuGet.Config'),'<configuration><packageSources><clear /></packageSources></configuration>');
  }
  const ui=openEditor(dir,start,{width,height,noColor});
  const {send,row}=ui;
  const rows=()=>Array.from({length:height},(_,i)=>row(i));
  const wait=(label,test,ms=5000)=>ui.wait(label,test,ms);
  const visible=(text,ms)=>wait(text,()=>rows().some(r=>r.includes(text)),ms);
  const focus=name=>wait(name,()=>row(height-1).startsWith(name === 'Editor' ? ' NORMAL ' : ' > ' + name + ' '));
  function point(label) {
    const y=rows().findIndex(s=>s.includes(label));
    assert(y>=0,label);
    return esc+'[<0;'+(row(y).indexOf(label)+1)+';'+(y+1);
  }
  function click(label) {
    const p=point(label);
    send(p+'M'+p+'m');
  }
  try {
    await visible('initial_text');
    send(files);
    await visible('> F3 Archivos');
    send('Account.cs\r');
    await visible('namespace Demo');
    await visible('Miembros');
    click('Ctrl+P');
    await visible('> F3 Archivos');
    click('Símbolos');
    await visible('Símbolos · '+(roslyn?'Roslyn':'Local'),roslyn?45000:5000);
    send('save');
    await visible('Account.Save');
    await visible('Order.Save');
    send(esc+'[B\r');
    await focus('Editor');
    await visible('Ln 6,');
    send(files+back+'avanzar');
    await visible('No disponible');
    await visible('F10');
    send('\r'+clear+'opciones');
    await visible('Editar · Opciones');
    await visible('Alt+,');
    // Replacing the result under a held button must cancel the release.
    const p=point('Editar · Opciones');
    send(p+'M'+clear+'tema de color');
    await visible('Herramientas · Tema de color');
    send(p+'m'+clear+'opciones');
    await visible('Editar · Opciones');
    send('\r');
    await visible('Buscar opciones');
    send(esc);
    await focus('Editor');
    send(esc+'OP');
    await focus('Árbol');
    send(files+'Account.cs\t');
    await visible('> F7 Texto');
    send(esc);
    await focus('Árbol');
    send(esc);
    await focus('Editor');
    send(esc+'[18~'+'public void');
    await visible('Account.cs:3');
    send(clear+'missing_search_31\r\t');
    await visible('> Símbolos');
    send(clear+'account.save');
    await visible('account.save▏');
    await visible('Account.Save');
    click('Account.Save');
    await focus('Editor');
    await visible('Ln 3,');
    send(files+back+'cerrar grupo');
    await visible('No disponible');
    send(esc);
    await focus('Editor');
    if(width>=100){
      send(esc+'OS');
      await focus('Salida');
      send(files);
      await focus('Búsqueda');
      send(esc);
      await focus('Salida');
      send(esc+'j');
      await focus('Terminal');
      click('Ctrl+P');
      await focus('Búsqueda');
      send(esc);
      await focus('Terminal');
      send(esc);
      await focus('Editor');
    }
    await ui.quit();
    console.log(width+'x'+height,roslyn?'Roslyn':'local','búsqueda unificada OK');
  } finally {
    await ui.dispose();
    // Roslyn may briefly retain the workspace after the editor exits on Windows.
    await rm(dir,{recursive:true,force:true,maxRetries:roslyn ? 15 : 5});
  }
}
if(roslyn) await check(145,45,'');
else await Promise.all([check(145,45,''),check(52,12,'1')]);
