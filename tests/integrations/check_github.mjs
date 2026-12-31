// Linux PTY regression, with a local gh fixture and no credentials or network.
import assert from 'node:assert/strict';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const dir=mkdtempSync(join(tmpdir(),'vv github-'));
const root=join(dir,'project');
const old=process.env.PATH;
const esc='\x1b';
let ui;
try {
  mkdirSync(root);
  writeFileSync(join(dir,'gh'),`#!/bin/sh
printf '%s\\n' "$@" > request
case "$*" in
 *noauth*) echo "gh auth login" >&2; exit 1;;
 *empty*) echo '[]'; exit 0;;
esac
echo '[{"number":6,"title":"Primero","state":"OPEN","url":"https://example.invalid/6"},{"number":9,"title":"Segundo","state":"OPEN","author":{"login":"demo"},"body":"Contenido de prueba","url":"https://example.invalid/9","headRefName":"dev","baseRefName":"main"}]'
`,{mode:0o755});
  process.env.PATH=dir+':'+old;
  ui=openEditor(dir,root,{width:120,height:28});
  const {send,row}=ui;
  const visible=s=>ui.wait(s,()=>Array.from({length:28},(_,i)=>row(i)).some(l=>l.includes(s)),5000);
  const args=()=>readFileSync(join(root,'request'),'utf8').trim().split('\n');
  await visible('Abrir archivo');
  for(const [index,type,state] of [[1,'issue','open'],[2,'issue','all'],[3,'pr','open'],[4,'pr','all']]){
    send(esc+'m'+(esc+'[C').repeat(3)+(esc+'[B').repeat(index)+'\r');
    await visible('> #6 OPEN');
    assert.deepEqual(args().slice(0,4),[type,'list','--state',state]);
    assert.equal(args()[7].includes('headRefName'),type==='pr');
    send(esc+'[B\r');
    await visible('Contenido de prueba');
    await visible('@demo · dev → main');
    send(esc);
    await visible('> #9 OPEN');
    send(esc);
    await visible(' NORMAL ');
  }
  send('\x10'+esc+'[Z'+'issues abiertos\r');
  await visible('> #6 OPEN');
  send('/empty results\r');
  await visible('Sin resultados');
  assert.deepEqual(args().slice(-2),['--search','empty results']);
  send('/'+('\x7f').repeat(13)+'noauth\r');
  await visible('gh auth login');
  send(esc);
  await visible(' NORMAL ');
  await ui.quit();
  console.log('GitHub · menú, comandos, detalle, búsqueda y autenticación OK');
} catch(e) {
  if(ui) console.error(ui.screen());
  throw e;
} finally {
  if(ui) await ui.dispose();
  process.env.PATH=old;
  rmSync(dir,{recursive:true,force:true});
}
