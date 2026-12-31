import assert from 'node:assert/strict';
import {existsSync, mkdirSync, mkdtempSync, writeFileSync, readFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const esc = '\x1b', right = esc+'[C', toggle = esc+',';
async function check(width,height,noColor) {
  const dir = mkdtempSync(join(tmpdir(),'vv-settings-'));
  const src = join(dir,'options.txt');
  const state = join(dir,'state','visualvim');
  const file = join(state,'settings.json');
  const read = () => JSON.parse(readFileSync(file,'utf8'));
  const start = () => openEditor(dir,src,{width,height,noColor});
  // The old standalone profile may still have user plugins installed.
  const plugin = join(dir,'config','visualvim','plugin');
  mkdirSync(plugin,{recursive:true});
  writeFileSync(join(plugin,'legacy.lua'),"vim.g.legacy_profile_loaded = true");
  writeFileSync(src,'original_text\n');
  let ui;
  const lines = () => Array.from({length:height},(_,y)=>ui.row(y));
  const click = label => {
    const y = lines().findIndex(line=>line.includes(label));
    assert(y>=0,label);
    const x = ui.row(y).indexOf(label);
    const prefix = esc+'[<0;'+(x+1)+';'+(y+1);
    ui.send(prefix+'M'+prefix+'m');
  };
  const verify = async (path,expected) => {
    ui.send(":call writefile([string([&number, &wrap, g:visualvim_backup_interval, g:visualvim_recovery])], '"+path+"')\r");
    await ui.wait(path,()=>existsSync(join(dir,path)),4000);
    assert.equal(readFileSync(join(dir,path),'utf8').trim(),expected);
  };
  try {
    ui=start();
    await ui.expect('original_text',5000);
    ui.send(":call writefile([$NVIM_APPNAME, string(exists('g:legacy_profile_loaded'))], 'profile.txt')\r");
    const profile = join(dir,'profile.txt');
    await ui.wait('perfil aislado',()=>existsSync(profile) && readFileSync(profile,'utf8').trim().length>0,4000);
    assert.deepEqual(readFileSync(profile,'utf8').trim().split(/\r?\n/),['visualvim','0']);
    if (width>=100) {
      click('Editar');
      await ui.expect('Opciones…',4000);
      click('Opciones…');
    } else ui.send(toggle);
    await ui.expect('Buscar opciones',4000);
    ui.send('nada123');
    await ui.expect('Sin coincidencias',4000);
    ui.send(esc);
    await ui.expect(' NORMAL ',4000);
    assert(!existsSync(file));
    ui.send(toggle);
    await ui.expect('Números de línea',4000);
    ui.send(right);
    await ui.wait('cambiar número',()=>lines().some(s=>s.includes('Números de línea')&&s.includes('[ ] No')),4000);
    if(width>=100) click('Apariencia'); else ui.send('\t');
    await ui.expect('Tema de color',4000);
    ui.send(right);
    await ui.expect('Claro',4000);
    ui.send('intervalo de copia');
    await ui.expect('Intervalo de copia',4000);
    ui.send(right);
    await ui.expect('3 s',4000);
    ui.send(esc+'[Z');
    await ui.expect('Tema de color',4000);
    ui.send('\t');
    await ui.expect('Copias automáticas',4000);
    await ui.wait('aviso de privacidad',()=>lines().some(s=>s.includes('sin cifrar')),4000);
    ui.send(right+'\t');
    await ui.expect('Restaurar sesión',4000);
    ui.send(right);
    await ui.wait('sesión desactivada',()=>lines().some(s=>s.includes('Restaurar sesión')&&s.includes('[ ] No')),4000);
    if(width>=100) click('Enter Aceptar'); else ui.send('\r');
    await ui.expect(' NORMAL ',4000);
    assert.equal(read().session,false);
    assert.equal(read().number,false);
    assert.equal(read().recovery,false);
    assert.equal(read().interval,3);
    assert.equal(readFileSync(join(state,'theme'),'utf8'),'light');
    await verify('live','[0, 1, 3, v:false]');
    await ui.quit();
    assert(!existsSync(join(state,'sessions')));
    ui=start();
    await ui.expect('original_text',5000);
    await verify('persisted','[0, 1, 3, v:false]');
    ui.send(toggle);
    await ui.expect('Buscar opciones',4000);
    ui.send(esc+'[15~');
    await ui.wait('valores predeterminados',()=>lines().some(s=>s.includes('Números de línea')&&s.includes('[x] Sí')),4000);
    ui.send(esc);
    await ui.expect(' NORMAL ',4000);
    assert.equal(read().number,false);
    ui.send(toggle);
    await ui.expect('Buscar opciones',4000);
    ui.send(esc+'[15~\r');
    await ui.expect(' NORMAL ',4000);
    await verify('defaults','[1, 1, 1, v:true]');
    assert.equal(readFileSync(join(state,'theme'),'utf8'),'studio-tui');
    assert.equal(readFileSync(src,'utf8'),'original_text\n');
    await ui.quit();
    console.log(width+'x'+height,'opciones, búsqueda, ratón, cancelación y persistencia OK');
  } finally {
    await ui?.dispose();
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}
await Promise.all([check(145,45,''),check(52,12,'1')]);
