// Compare UI-29 and the current executable via the same Unix PTY or Windows ConPTY.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { openEditor } from './terminal.mjs';

const read = path => readFileSync(path, 'utf8');

async function resources(host) {
  if (process.platform === 'win32') {
    const script = `
      $ErrorActionPreference='Stop'
      $app = @(Get-CimInstance Win32_Process -Filter "ParentProcessId=${host} AND Name='visualvim.exe'")
      if ($app.Count -ne 1) { throw 'Expected one IDE' }
      $child = @(Get-CimInstance Win32_Process -Filter "ParentProcessId=$($app[0].ProcessId) AND Name='nvim.exe'")
      if ($child.Count -ne 1) { throw 'Expected one embedded Neovim' }
      $ids = $app[0].ProcessId, $child[0].ProcessId
      $start = Get-Process -Id $ids
      $cpu = ($start | Measure-Object CPU -Sum).Sum
      $memory = ($start | Measure-Object WorkingSet64 -Sum).Sum
      $timer = [Diagnostics.Stopwatch]::StartNew()
      Start-Sleep -Seconds 2
      $delta = (Get-Process -Id $ids | Measure-Object CPU -Sum).Sum - $cpu
      '{0} KiB cpu={1}%' -f ($memory / 1KB),[math]::Round(100*$delta/$timer.Elapsed.TotalSeconds,2)
    `;
    return execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script],
      { encoding: 'utf8', timeout: 20000 }).trim();
  }
  const child = pid => {
    const id = read('/proc/' + pid + '/task/' + pid + '/children').trim();
    assert.match(id, /^\d+$/);
    return id;
  };
  const app = child(host);
  const ids = [app, child(app)];
  const hz = Number(execFileSync('getconf', ['CLK_TCK']));
  const ticks = () => ids.reduce((sum, pid) => {
    const stat = read('/proc/' + pid + '/stat').split(' ');
    return sum + Number(stat[13]) + Number(stat[14]);
  }, 0);
  const rss = ids.reduce((sum, pid) =>
    sum + Number(read('/proc/' + pid + '/status').match(/VmRSS:\s+(\d+)/)[1]), 0);
  const before = ticks();
  const start = performance.now();
  await sleep(2000);
  const cpu = (ticks() - before) * 100000 / hz / (performance.now() - start);
  return rss + ' KiB cpu=' + cpu.toFixed(2) + '%';
}

async function measure(executable) {
  const dir = mkdtempSync(join(tmpdir(), 'vv-perf-'));
  const file = join(dir, 'sample.txt');
  writeFileSync(file, 'first_line\nsecond_line\n');
  let receive;
  function until(token) {
    const start = performance.now();
    return new Promise((done, fail) => {
      let text = '';
      const timer = setTimeout(() => fail(Error('Timeout: ' + token)), 10000);
      receive = chunk => {
        text += chunk;
        if (!text.includes(token)) return;
        clearTimeout(timer);
        receive = undefined;
        done(performance.now() - start);
      };
    });
  }
  const started = until('first_line');
  const ui = openEditor(dir, file, {
    executable, width: 90, height: 25, pollMs: 1, onOutput: chunk => receive?.(chunk),
  });
  const send = (key, token) => {
    const result = until(token);
    ui.send(key);
    return result;
  };
  try {
    const startup = await started;
    await send('i', 'INSERT');
    const input = 'zx'.repeat(30);
    const samples = [];
    for (const ch of input) samples.push(await send(ch, ch));
    await send('\x1b', 'NORMAL');
    await sleep(500);
    const usage = await resources(ui.hostPid);
    let exitCode;
    ui.exit.then(code => { exitCode = code; });
    ui.send(':wq\r');
    await ui.wait('exit', () => exitCode !== undefined, 10000);
    assert.equal(exitCode, 0);
    assert.equal(read(file).split(/\r?\n/)[0], input + 'first_line');
    const p95 = samples.sort((a, b) => a - b)[56];
    return 'start=' + startup.toFixed(2) + ' ms p95=' + p95.toFixed(2) + ' ms rss=' + usage;
  } finally {
    await ui.dispose();
    await rm(dir, {recursive: true, force: true, maxRetries: 5});
  }
}

assert.equal(process.argv.length, 4, 'Specify paths to UI-29 and the current executable');
for (let i = 1; i <= 3; i++) {
  for (const [index, label] of ['UI-29', 'INT-13'].entries()) {
    console.log(label, i, await measure(resolve(process.argv[index + 2])));
  }
}
