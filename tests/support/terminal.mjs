// Shared PTY driver. Neovim uses ConPTY on Windows and a Unix PTY on Linux.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { accessSync, appendFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

export const root = join(import.meta.dirname, '..', '..');
export const exe = join(
  root,
  'target',
  'release',
  process.platform === 'win32' ? 'visualvim.exe' : 'visualvim',
);

export function openEditor(folder, src, { width = 145, height = 45, noColor = process.env.NO_COLOR, executable = exe, onOutput, pollMs = 40 } = {}) {
  accessSync(executable);
  // Keep the headless host processing PTY events while waiting for keystrokes.
  const input = join(folder, 'keys.txt');
  mkdirSync(join(folder, 'state'), { recursive: true });
  writeFileSync(input, '');
  const bridge = `
local job = vim.fn.jobstart({vim.env.VV_EXE,vim.env.VV_SRC},{
  pty=true,width=tonumber(vim.env.VV_WIDTH),height=tonumber(vim.env.VV_HEIGHT),
  on_stdout=function(_,lines) io.stdout:write(table.concat(lines,"\\n"));io.stdout:flush() end,
  on_exit=function(_,code) vim.cmd(code==0 and "qa!" or "cq") end
})
assert(job>0)
local pos, last=0, nil
while vim.fn.jobwait({job},tonumber(vim.env.VV_POLL))[1]==-1 do
  local size=io.open("size.txt","rb")
  if size then
    local value=size:read("*a")
    size:close()
    local w,h=value:match("^(%d+)x(%d+)$")
    if w and value~=last then
      vim.fn.jobresize(job,tonumber(w),tonumber(h))
      last=value
    end
  end
  local f=assert(io.open("keys.txt","rb"))
  f:seek("set",pos)
  local keys=f:read("*a")
  f:close()
  if #keys>0 then vim.fn.chansend(job,keys); pos=pos+#keys end
end
`;
  const editor = spawn(
    'nvim',
    ['--clean', '--headless', '-i', 'NONE', '-c', 'lua assert(loadstring(vim.env.VV_BRIDGE))()'],
    {
      cwd: folder,
      env: {
        ...process.env,
        VV_BRIDGE: bridge,
        VV_EXE: executable,
        VV_POLL: String(pollMs),
        VV_SRC: src,
        VV_WIDTH: String(width),
        VV_HEIGHT: String(height),
        NO_COLOR: noColor ?? '',
        DOTNET_CLI_TELEMETRY_OPTOUT: '1',
        DOTNET_NOLOGO: '1',
        TERM: 'xterm-256color',
        LOCALAPPDATA: join(folder, 'state'),
        XDG_STATE_HOME: join(folder, 'state'),
        XDG_CONFIG_HOME: join(folder, 'config'),
        XDG_DATA_HOME: join(folder, 'data'),
        XDG_CACHE_HOME: join(folder, 'cache'),
      },
    },
  );
  let startupError;
  editor.once('error', (error) => {
    startupError = error;
  });
  const exit = new Promise((resolve) => editor.once('close', resolve));
  let output = '';
  // Ratatui uses absolute cursor positions and repaints only changed cells.
  // Retain the old cells across keystrokes, but only match repainted rows.
  const rows = Array.from({ length: height }, () => Array(width).fill(' '));
  const changed = new Set();
  let pending = '',
    x = 0,
    y = 0;
  function paint(chunk) {
    pending += chunk;
    while (pending.length) {
      if (pending.startsWith('\x1b')) {
        const control = /^\x1b(?:\[([0-9;?<>]*)([a-zA-Z~])|\][^\x07]*?\x07)/.exec(pending);
        if (!control) {
          if (pending.length < 512) return;
          pending = pending.slice(1);
          continue;
        }
        if (control[2] === 'H' || control[2] === 'f') {
          const [row, col] = control[1].split(';').map(Number);
          y = (row || 1) - 1;
          x = (col || 1) - 1;
        }
        pending = pending.slice(control[0].length);
        continue;
      }
      const end = pending.indexOf('\x1b');
      const run = end < 0 ? pending : pending.slice(0, end);
      for (const ch of run) {
        if (ch === '\r') x = 0;
        else if (ch === '\n') y++;
        else if (rows[y] && x < rows[y].length) {
          rows[y][x++] = ch;
          changed.add(y);
        }
      }
      pending = pending.slice(run.length);
    }
  }
  for (const stream of [editor.stdout, editor.stderr])
    stream.setEncoding('utf8').on('data', (s) => {
      onOutput?.(s);
      paint(s);
      output = (output + s).slice(-128000);
    });
  function screen() {
    return [...changed].map((i) => rows[i].join('').trimEnd()).join('\n');
  }
  function send(keys) {
    changed.clear();
    output = '';
    appendFileSync(input, keys);
  }
  async function wait(label, condition, ms = 30000) {
    const end = Date.now() + ms;
    do {
      if (startupError) throw startupError;
      if (await condition()) return;
      if (editor.signalCode || (editor.exitCode !== null && editor.exitCode !== 0)) break;
      await sleep(100);
    } while (Date.now() < end);
    throw Error(label + ' ' + (screen() || output).slice(-1400));
  }
  const expect = (text, ms) => wait(text, () => screen().includes(text), ms);
  async function quit() {
    send(':qa!\r');
    await wait('cierre', () => editor.exitCode !== null, 10000);
    assert.equal(await exit, 0);
  }
  async function dispose() {
    if (!startupError && editor.exitCode === null && !editor.signalCode) {
      send('\x1b');
      await sleep(200);
      send(':qa!\r');
      const timeout = setTimeout(() => editor.kill('SIGKILL'), 6500);
      await exit;
      clearTimeout(timeout);
    }
  }
  const resize = (w, h) => {
    changed.clear();
    rows.length = 0;
    for (let i = 0; i < h; i++) rows.push(Array(w).fill(' '));
    writeFileSync(join(folder, 'size.txt'), w + 'x' + h);
  };
  const resizeWidth = w => resize(w, height);
  return { hostPid: editor.pid, send, resize, resizeWidth, row: (y) => rows[y].join(''), wait, expect, screen, raw: () => output, exit, quit, dispose };
}
