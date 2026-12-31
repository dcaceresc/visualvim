// Run with Node 22+ after cargo build --release. Only uses a temporary local API.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { openEditor } from '../support/terminal.mjs';

const folder = mkdtempSync(join(tmpdir(), 'VisualVim API á '));
const src = join(folder, 'Program.cs');
const portProbe = createServer();
await new Promise((ok, fail) => portProbe.once('error', fail).listen(0, '127.0.0.1', ok));
const url = 'http://127.0.0.1:' + portProbe.address().port;
await new Promise((ok) => portProbe.close(ok));
mkdirSync(join(folder, 'Properties'));
writeFileSync(
  join(folder, 'NuGet.Config'),
  '<configuration><packageSources><clear/></packageSources></configuration>',
);
writeFileSync(
  join(folder, 'Example.csproj'),
  `<Project Sdk="Microsoft.NET.Sdk.Web">
    <PropertyGroup>
      <TargetFramework>net10.0</TargetFramework>
      <ImplicitUsings>enable</ImplicitUsings>
    </PropertyGroup>
    <Target Name="WaitForCancellation" BeforeTargets="CoreCompile" Condition="Exists('pause.mjs') and '$(DesignTimeBuild)' != 'true'">
      <Exec Command="node pause.mjs" />
    </Target>
  </Project>`,
);
// Wait for a real MSBuild descendant instead of trying to cancel a fast build by timing.
const pause = join(folder, 'pause.mjs');
const marker = join(folder, 'build.pid');
writeFileSync(
  pause,
  `import {writeFileSync} from 'node:fs';
writeFileSync('build.pid', String(process.pid));
setTimeout(() => process.exit(1), 90000);`,
);
writeFileSync(
  join(folder, 'Properties', 'launchSettings.json'),
  JSON.stringify({
    profiles: {
      test: {
        commandName: 'Project',
        applicationUrl: url,
        environmentVariables: { SAMPLE: 'value' },
        commandLineArgs: '--message "hello world"',
      },
    },
  }),
);
const good = `var app = WebApplication.CreateBuilder(args).Build();
static int Increment(int id) {
    var result = id + 1;
    return result;
}
app.MapGet("/{number:int}", (int number) => Increment(number));
app.MapGet("/", () => "ok-" + Environment.GetEnvironmentVariable("SAMPLE") + "-" + app.Configuration["message"] + "-" + Environment.ProcessId); app.Run();
`;
writeFileSync(src, good);

const { send, wait, expect, screen, row, quit, dispose } = openEditor(folder, src);
async function get(path = '/', timeout = 600) {
  try {
    const r = await fetch(url + path, {
      signal: AbortSignal.timeout(timeout),
      headers: { connection: 'close' },
    });
    return await r.text();
  } catch {
    return null;
  }
}
const f5 = '\x1b[15~',
  f6 = '\x1b[17~',
  f8 = '\x1b[19~',
  f9 = '\x1b[20~',
  f10 = '\x1b[21~';
async function running(prefix = 'ok', previous = 0) {
  let pid;
  await wait('API ' + prefix, async () => {
    const value = await get();
    if (!value?.startsWith(prefix + '-value-hello world-')) return false;
    pid = Number(value.split('-').at(-1));
    return pid > 0 && pid !== previous;
  }, 60000);
  return pid;
}
async function stoppedPid(pid) {
  await wait(
    'PID ' + pid,
    () => {
      try {
        process.kill(pid, 0);
        return false;
      } catch (e) {
        if (e.code !== 'ESRCH') throw e;
      }
      return true;
    },
    9000,
  );
}
async function stopped(pid) {
  await stoppedPid(pid);
  await wait(
    'puerto',
    () =>
      new Promise((resolve, reject) => {
        const server = createServer();
        server.once('error', (e) => (e.code === 'EADDRINUSE' ? resolve(false) : reject(e)));
        server.listen(Number(new URL(url).port), '127.0.0.1', () =>
          server.close(() => resolve(true)),
        );
      }),
    9000,
  );
}
async function breakpoint() {
  let done = false;
  const response = get('/41', 25000).finally(() => {
    done = true;
  });
  await expect('Variables', 12000);
  await expect('F5 Continuar');
  await expect('F10 Avanzar');
  await expect('En pausa');
  await wait('id = 41', () => /id\s*=\s*41/.test(screen()), 5000);
  // The variables panel can render before the editor moves to the paused line.
  await expect('▶', 5000);
  assert(!done);
  send('\x1bOS');
  await expect('> Variables', 3000);
  // Change palettes during the pause and return to the same debugger pane.
  send('\x1bt');
  await expect('Tema de color', 3000);
  send('j\r');
  await expect('> Variables', 3000);
  assert(row(0).includes('F5 Continuar'));
  assert(!done);
  send('\t');
  await expect('> Pila', 3000);
  send('j\r');
  await expect('number = 41', 4000);
  send('k\r');
  await expect('id = 41', 4000);
  send('\t');
  await expect('> Salida', 3000);
  send('\t');
  await expect('> Variables', 3000);
  send('\x1b');
  await expect(' NORMAL ', 3000);
  send(f10);
  await wait('result = 42', () => /result\s*=\s*42/.test(screen()), 10000);
  assert(!done);
  send(f5);
  assert.equal(await response, '42');
  console.log('F9, variables, F10 y continuar OK');
}
let external;
try {
  await expect('Debug', 8000);
  const lines=()=>Array.from({length:45},(_,i)=>row(i));
  assert(!lines().some(s=>s.includes('Salida')||s.includes('Terminal')));
  console.log('Editor OK');
  const build = '\x1b[<0;' + (row(0).indexOf('Compilar') + 1) + ';1';
  send(build + 'M' + build + 'm');
  await expect('Ctrl+Mayús+B', 4000);
  send('\r');
  await wait(
    'proceso de MSBuild',
    () => existsSync(marker) && Number(readFileSync(marker, 'utf8')) > 0,
    60000,
  );
  await expect('Cancelar');
  const building = Number(readFileSync(marker, 'utf8'));
  send(f6 + 'x');
  await stoppedPid(building);
  await expect('Detenido', 9000);
  unlinkSync(pause);
  console.log('Cancelación de MSBuild y cierre del descendiente OK');
  send('\x1bj');
  await expect('Terminal ·',7000);
  send(f6 + 'r');
  await expect('Salida de compilación',5000);
  assert(!lines().some(s=>s.includes('Terminal ·')));
  const first = await running();
  await expect('Reiniciar');
  console.log('Run', first);
  send(f6 + 'i');
  const next = await running('ok', first);
  await stoppedPid(first);
  send(f6 + 'x');
  await stopped(next);
  await expect('Detenido');
  console.log('Reinicio y parada OK');
  writeFileSync(src, good + 'int broken = ;\n#warning Revisar el ejemplo\n');
  send(f6 + 'r');
  await expect('CS1525');
  await expect('Fall');
  assert.equal(await get(), null);
  await expect('Problemas (2)');
  await expect('CS1030');
  await expect('8:14');
  const panelLine = (text) =>
    Array.from({ length: 45 }, (_, i) => row(i)).find((s) => s.includes(text)) ?? '';
  const assertPosition = async (file, expected) => {
    const destination = join(folder, file);
    send(":call writefile([line('.') . ':' . col('.')], '" + file + "')\r");
    await wait(
      file,
      () => existsSync(destination) && readFileSync(destination, 'utf8').trim() === expected,
      4000,
    );
  };
  send(f8);
  await sleep(300);
  await assertPosition('position-f8', '8:14');
  send('\x1bOS');
  await expect('> Problemas');
  send('\t');
  await expect('> Salida');
  await expect('1 error');
  await expect('1 aviso');
  send('\t');
  await expect('> Problemas');
  await wait('selección conservada', () => panelLine('CS1525').startsWith('│>'), 4000);
  send('\r');
  await sleep(250);
  await assertPosition('position-enter', '8:14');
  send('\x1bOSff');
  await expect('f Avisos');
  await wait(
    'filtro de avisos',
    () => panelLine('CS1030').startsWith('│>') && !panelLine('CS1525'),
    4000,
  );
  send('\r');
  await sleep(250);
  await assertPosition('position-warning', '9:10');
  send('\x1bOSf');
  await expect('f Todos');
  send('\x1b');
  await sleep(200);
  send(f8);
  await sleep(300);
  send('2dd');
  await sleep(200);
  send(f6 + 'b');
  await expect('Guardar', 4000);
  send('\x1b');
  await sleep(300);
  assert(readFileSync(src, 'utf8').includes('broken'));
  send(f6 + 'b');
  await expect('Guardar', 4000);
  send('s');
  await expect('Finalizado');
  assert.equal(readFileSync(src, 'utf8').replaceAll('\r\n', '\n'), good);
  console.log('Error, F8, cancelar, guardar y compilar OK');
  send('3G');
  await sleep(250);
  send(f9);
  await expect('○', 3000);
  {
    send(f5);
    const debug = await running();
    console.log('Depuración', debug);
    await expect('●', 8000);
    await breakpoint();
    send(f6 + 'x');
    await stopped(debug);
    await expect('Detenido');
  }
  external = spawn(
    'dotnet',
    ['bin/Debug/net10.0/Example.dll', '--urls', url, '--message', 'hello world'],
    { cwd: folder, env: { ...process.env, SAMPLE: 'value' }, stdio: 'ignore' },
  );
  assert.equal(await running(), external.pid);
  send(f6 + 'a' + external.pid + '\r');
  await expect('Depur');
  await expect('PID ' + external.pid);
  await expect('Desconectar');
  await expect('●', 8000);
  await breakpoint();
  send(f6 + 'x');
  await expect('Desconectado');
  assert.equal(await get('/41', 5000), '42');
  assert.equal(external.exitCode, null);
  const closed = new Promise((ok) => external.once('exit', ok));
  external.kill();
  await closed;
  console.log('Adjuntar y desconectar OK');
  send(f6 + 'w');
  const watch = await running();
  await expect('Hot Reload');
  await sleep(1000);
  writeFileSync(src, good.replace('ok-', 'updated-'));
  assert.equal(await running('updated'), watch);
  console.log('Hot Reload sin cambiar PID OK');
  await quit();
  await stopped(watch);
  console.log('Cierre OK');
} catch (error) {
  console.error(Array.from({length: 45}, (_, i) => row(i).trimEnd()).join('\n'));
  throw error;
} finally {
  await dispose();
  if (external && external.exitCode === null && !external.killed) {
    const closed = new Promise((ok) => external.once('exit', ok));
    external.kill();
    await closed;
  }
  await rm(folder, { recursive: true, force: true, maxRetries: 5 });
}
