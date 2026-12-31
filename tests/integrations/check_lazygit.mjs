// Run with --real to exercise an installed Lazygit in an isolated repository.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {delimiter,join} from 'node:path';
import {openEditor} from '../support/terminal.mjs';

const windows=process.platform==='win32';
const esc='\x1b';
const menu=esc+'m'+(esc+'[C').repeat(3);
const run=(cmd,args,opts={})=>execFileSync(cmd,args,{encoding:'utf8',...opts}).trim();

async function check(scenario) {
  const dir=mkdtempSync(join(tmpdir(),'VisualVim Git-'));
  const root=join(dir,'repo');
  const home=join(dir,'home');
  const before={...process.env};
  const git=(...args)=>run('git',args,{cwd:root});
  let ui;
  try {
    mkdirSync(home);
    mkdirSync(root);
    mkdirSync(join(root,'sub'));
    // Avoid inheriting a parent checkout, hooks or an existing index.
    for(const key of Object.keys(process.env)) if(key.startsWith('GIT_')) delete process.env[key];
    // Keep the test's Git identity, Lazygit state and configuration temporary.
    Object.assign(process.env,{HOME:home,USERPROFILE:home,GIT_CONFIG_NOSYSTEM:'1',
      GIT_CONFIG_GLOBAL:join(home,'gitconfig'),LG_CONFIG_FILE:join(home,'config.yml'),
      LG_CONFIG_DIR:home,LANG:'C',LC_ALL:'C'});
    if (!windows) process.env.SHELL='/bin/sh';
    writeFileSync(process.env.LG_CONFIG_FILE,'disableStartupPopups: true\nconfirmOnQuit: false\ngui:\n  language: en\ngit:\n  autoFetch: false\nupdate:\n  method: never\n');
    writeFileSync(join(root,'original.txt'),'unchanged\n');
    if(scenario!=='outside'){
      git('init','-q','-b','base');
      assert.equal(git('remote'),'');
      git('add','original.txt');
      git('-c','user.name=Test','-c','user.email=test@example.invalid','commit','-qm','initial');
      writeFileSync(join(root,'sample.txt'),'hello\n');
    }
    if(windows && scenario==='missing'){
      process.env.PATH=process.env.PATH.split(delimiter)
        .filter(folder=>!existsSync(join(folder,'lazygit.exe'))).join(delimiter);
    }
    if(!windows && ['missing','noGit','failure'].includes(scenario)){
      const bin=join(dir,'bin');
      mkdirSync(bin);
      const tools=scenario==='noGit'?['nvim','sh']:['nvim','git','sh'];
      for(const cmd of tools) symlinkSync(run('which',[cmd]),join(bin,cmd));
      if(scenario==='failure') writeFileSync(join(bin,'lazygit'),'#!/bin/sh\nexit 17\n',{mode:0o755});
      process.env.PATH=bin;
    }
    let height=45;
    ui=openEditor(dir,root,{width:145,height});
    const {send,row}=ui;
    const lines=()=>Array.from({length:height},(_,i)=>row(i));
    const wait=(label,condition)=>ui.wait(label,condition,7500);
    const visible=label=>wait(label,()=>lines().some(s=>s.includes(label)));
    const focus=label=>wait(label,()=>row(height-1).startsWith(label === 'Editor' ? ' NORMAL ' : ' > ' + label + ' '));
    const pid=async file=>{
      const path=join(root,'sub',file);
      send((windows?'$PID | Set-Content ':'echo $$ > ')+file+'\r');
      await wait('PID '+file,()=>existsSync(path) && Number(readFileSync(path,'utf8'))>0);
      return Number(readFileSync(path,'utf8'));
    };
    await visible('Abrir archivo');
    if(!['outside','noGit'].includes(scenario)) {
      await wait('rama inferior',()=>row(height-1).includes('base*'));
      assert(!row(0).includes('base*'));
    }
    const clickBranch=()=>{
      const x=row(height-1).indexOf('base*')+1;
      assert(x>0);
      const point=esc+'[<0;'+x+';'+height;
      send(point+'M'+point+'m');
    };
    if(scenario==='failure'){
      send(menu);
      await visible('Abrir Lazygit');
      send('\r');
      await visible('salió con código 17');
      await focus('Editor');
    } else if(scenario!=='real'){
      if(scenario==='missing') clickBranch();
      else send(esc+'g');
      await visible(scenario==='outside'?'Sin repositorio Git disponible':
        scenario==='noGit'?'Falta Git en PATH':'Falta lazygit en PATH');
      assert(!lines().some(s=>s.includes('Rama y cambios locales')));
      send(esc);
      await focus('Editor');
    }else{
      clickBranch();
      await focus('Lazygit');
      await visible('sample.txt');
      send('q');
      await focus('Editor');
      send(esc+'j');
      await focus('Terminal');
      await visible('Terminal ·');
      if(windows) await visible('PS ');
      send('cd sub\r');
      if(windows) await visible('sub>');
      const original=await pid('before.pid');
      if(!windows) {
        send(`sh -c 'echo $$ > child.pid; read line; echo "$$ $line" > done.txt'\r`);
        await wait('child started',()=>existsSync(join(root,'sub','child.pid')));
      }
      send(esc+'g');
      await focus('Lazygit');
      assert(row(height-1).includes('base*'));
      await visible('sample.txt');
      send('?');
      await visible('Type to filter');
      send(esc);
      await wait('Esc sigue en Lazygit',()=>!lines().some(s=>s.includes('Type to filter')) && row(height-1).includes('Lazygit'));
      height=28;
      ui.resize(96,height);
      await wait('PTY redimensionada',()=>row(height-1).includes('Lazygit') && lines().some(s=>s.includes('sample.txt')));
      git('branch','-m','ui32');
      writeFileSync(join(root,'added.txt'),'from git session\n');
      height=45;
      ui.resize(145,height);
      await wait('PTY ampliada',()=>row(height-1).includes('Lazygit') && lines().some(s=>s.includes('sample.txt')));
      send('q');
      await focus('Terminal');
      await visible('ui32*');
      await visible('added.txt');
      if(!windows){
        send('resume32\r');
        const sub=join(root,'sub');
        await wait('child resumed',()=>existsSync(join(sub,'done.txt')));
        assert.equal(readFileSync(join(sub,'done.txt'),'utf8').trim(),
          readFileSync(join(sub,'child.pid'),'utf8').trim()+' resume32');
      }
      assert.equal(await pid('after.pid'),original);
      send(esc);
      await focus('Editor');
      send(esc+'OP');
      await focus('Árbol');
      send('\x10'+esc+'[Z'+'lazygit\r');
      await focus('Lazygit');
      await visible('added.txt');
      send('q');
      await focus('Árbol');
      send(esc);
      await focus('Editor');
      assert.equal(git('remote'),'');
    }
    await ui.quit();
    console.log(scenario,'UI-32 OK');
  } catch(error) {
    if(ui) console.error(ui.screen().slice(0,600));
    throw error;
  } finally {
    if(ui) await ui.dispose();
    for(const key of Object.keys(process.env)) if(!(key in before)) delete process.env[key];
    Object.assign(process.env,before);
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}
await check('outside');
await check('missing');
if(!windows){
  await check('noGit');
  await check('failure');
}
if(process.argv.includes('--real')) await check('real');
