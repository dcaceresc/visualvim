// Exercise a real interactive PTY inside VisualVim's outer terminal.
import assert from 'node:assert/strict';
import {setTimeout as sleep} from 'node:timers/promises';
import { mkdtempSync, mkdirSync, unlinkSync, readFileSync, existsSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { openEditor } from '../support/terminal.mjs';

const windows = process.platform === 'win32';
const toggle = '\x1bj';
const esc = '\x1b';
if (!windows) process.env.SHELL = '/bin/sh';

async function check(width, height) {
  const folder = mkdtempSync(join(tmpdir(), 'VisualVim UI17-'));
  const root = join(folder, 'Demo');
  mkdirSync(root);
  const pidFile = join(root, 'shell.pid');
  const ui = openEditor(folder, root, {width, height});
  const {row, wait, send, expect} = ui;
  const lines = () => Array.from({length:height}, (_,i) => row(i));
  const focus = label => wait(label, () => row(height-1).startsWith(label === 'Editor' ? ' NORMAL ' : ' > ' + label + ' '), 5000);
  const command = (ps, sh) => send((windows ? ps : sh) + '\r');
  const hosted = () => wait('shell', () => lines().some(s => s.includes('Terminal ·')), 7000);
  const pid = async () => {
    command('$PID | Set-Content shell.pid', 'echo $$ > shell.pid');
    await wait('PID en la raíz', () => existsSync(pidFile) && Number(readFileSync(pidFile,'utf8')) > 0, 10000);
    return Number(readFileSync(pidFile,'utf8'));
  };
  const stopped = async (id) => wait('cerrar proceso', () => {
    try { process.kill(id, 0); return false; } catch (e) { return e.code === 'ESRCH'; }
  }, 5000);
  try {
    await expect('Abrir archivo', 6000);
    assert(!lines().some(s=>s.includes('Salida') || s.includes('Terminal')));
    const choose = async label => {
      send(esc+'m'+(esc+'[C').repeat(2));
      await expect('Mostrar u ocultar panel',4000);
      const y=lines().findIndex(s=>s.includes(label));
      assert(y>0);
      const point=esc+'[<0;'+(row(y).indexOf(label)+1)+';'+(y+1);
      send(point+'M'+point+'m');
    };
    await choose('Terminal');
    await focus('Terminal');
    await hosted();
    const first = await pid();
    command('$vv=8541; $vv+12', 'vv=8541; echo $((vv+12))');
    await expect('8553', 5000);
    if (width >= 100) {
      assert(!lines().some(s=>s.includes('Salida')));
      const edge=height-1-Math.floor(height/4);
      assert.equal(row(edge),'╭'+'─'.repeat(width-2)+'╮');
      await choose('Salida');
      await focus('Salida');
      assert(!lines().some(s=>s.includes('Terminal ·')));
      assert.equal(row(edge),'╭'+'─'.repeat(width-2)+'╮');
      send(toggle);
      await focus('Terminal');
      await hosted();
      send(esc + 'z');
      await focus('Editor');
      await wait('editor maximizado', () => !row(2).includes('Restaurar') && !lines().some(s => s.includes('Terminal ·')), 4000);
      send(esc + 'z');
      await hosted();
      send(toggle);
      await focus('Terminal');
      command('$vv+13', 'echo $((vv+13))');
      await expect('8554', 5000);
      ui.resizeWidth(80);
      await wait('terminal estrecha', () => row(height-1).slice(0,80).startsWith(' > Terminal '), 5000);
      command('$vv+16', 'echo $((vv+16))');
      await expect('8557', 5000);
      ui.resizeWidth(width);
      await hosted();
      assert(!lines().some(s=>s.includes('Salida')));
    }
    command("echo ('START'+'WAIT'); Start-Sleep 20", "echo START''WAIT; sleep 20");
    await expect('STARTWAIT', 3000);
    send('\x03');
    if (windows) await expect('PS ', 4000);
    else await sleep(300);
    send('\x1b[200~' + (windows ? '$vv+24' : 'echo $((vv+24))') + '\x1b[201~\r');
    await expect('8565', 6000);
    send(esc);
    await focus('Editor');
    assert(lines().some(s => s.includes('Abrir archivo')));
    send(toggle);
    await focus('Terminal');
    command('$vv+30', 'echo $((vv+30))');
    await expect('8571', 5000);
    send('exit\r');
    await focus('Editor');
    await stopped(first);
    unlinkSync(pidFile);
    send(toggle);
    await hosted();
    const second = await pid();
    assert.notEqual(first,second);
    send(toggle);
    await focus('Editor');
    assert(!lines().some(s=>s.includes('Terminal ·') || s.includes('Salida')));
    await ui.quit();
    await stopped(second);
    console.log(width + 'x' + height, 'terminal, foco, sesión y cierre OK');
  } catch (e) {
    console.error(lines().slice(-12).join('\n'));
    throw e;
  } finally {
    await ui.dispose();
    await rm(folder, {recursive:true, force:true, maxRetries:5});
  }
}
await check(145,45);
await check(80,24);
