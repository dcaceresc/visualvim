// Linux only. Capture a temporary Web API through the same PTY as the UI tests.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {tmpdir} from 'node:os';
import {setTimeout as sleep} from 'node:timers/promises';
import {openEditor} from '../../tests/support/terminal.mjs';

const dest=resolve(process.argv[2] || 'target/ui-33');
const tmp=mkdtempSync(join(tmpdir(),'vv33-'));
const renderer=join(tmp,'render');
const esc='\x1b';
const code=`using Checkout.Services;

var builder = WebApplication.CreateBuilder(args);
builder.Services.AddSingleton<OrderService>();

var app = builder.Build();

app.MapPost("/checkout", async (Order order, OrderService service) =>
{
    var result = await service.ProcessOrderAsync(order);
    if (result.IsSuccess)
    {
        await service.UpdateInventoryAsync(order.Items);
        return Results.Ok(result);
    }
    return Results.BadRequest(result);
});

app.MapPost("/stock", (Order order, OrderService service) =>
    service.UpdateStockAsync(order.Items));
app.MapPost("/inventory", (Order order, OrderService service) =>
    service.UpdateInventoryAsync(order.Items));

app.Run();
`;
const service=`namespace Checkout.Services;
public record Order(int[] Items);
public record Receipt(bool IsSuccess);
public class OrderService
{
    public Task<Receipt> ProcessOrderAsync(Order order) => Task.FromResult(new Receipt(true));
    public Task UpdateInventoryAsync(int[] items) => Task.CompletedTask;
    public Task UpdateStockAsync(int[] items) => Task.CompletedTask;
}
`;

async function capture(width,height) {
  const id=width+'x'+height;
  const folder=join(tmp,id);
  const root=join(folder,'Checkout');
  const src=join(root,'src');
  const file=join(src,'Program.cs');
  for(const name of ['Services','Controllers','Models','Data']) mkdirSync(join(src,name),{recursive:true});
  writeFileSync(join(root,'Checkout.slnx'),'<Solution><Project Path="src/Checkout.csproj"/></Solution>');
  writeFileSync(join(root,'NuGet.Config'),'<configuration><packageSources><clear /></packageSources></configuration>');
  writeFileSync(join(src,'Checkout.csproj'),'<Project Sdk="Microsoft.NET.Sdk.Web"><PropertyGroup><TargetFramework>net10.0</TargetFramework><ImplicitUsings>enable</ImplicitUsings></PropertyGroup></Project>');
  writeFileSync(join(src,'Services','OrderService.cs'),service);
  writeFileSync(join(src,'appsettings.json'),'{}');
  writeFileSync(join(src,'README.md'),'# Checkout');
  writeFileSync(file,code);
  execFileSync('git',['init','-q','-b','main'],{cwd:root});
  let stream='';
  const ui=openEditor(folder,file,{width,height,noColor:width===52?'1':'',onOutput:s=>stream+=s});
  const {row,send,wait}=ui;
  function snapshot(name){
    const svg=execFileSync(renderer,[String(width),String(height)],{input:stream,maxBuffer:4*1024*1024});
    execFileSync('rsvg-convert',['-o',join(dest,name+'.png')],{input:svg});
  }
  const lines=()=>Array.from({length:height},(_,y)=>row(y));
  const visible=(text,ms=8000)=>wait(text,()=>lines().some(s=>s.includes(text)),ms);
  const click=(label,y,offset=0)=>{
    const x=row(y).indexOf(label);
    assert(x>=0,label+' in '+row(y));
    const pos=esc+'[<0;'+(x+offset+1)+';'+(y+1);
    send(pos+'M'+pos+'m');
  };
  const focus=label=>wait('focus '+label,()=>row(height-1).startsWith(label === 'Editor' ? ' NORMAL ' : ' > ' + label + ' '),4000);
  try {
    await visible('Program.cs [C#]');
    await visible('Debug');
    await visible('main*');
    assert(!lines().some(s=>s.includes('Terminal') || s.includes('Salida de compilación')));
    if(width===164){
      await sleep(300);
      snapshot('inicio');
    }
    send(esc+'[17~b');
    await visible('Finalizado · 0',45000);
    assert(!lines().some(s=>s.includes('Terminal')));
    // Use the local completion provider, also on hosts with global .NET tools.
    send(':lua for _,c in ipairs(vim.lsp.get_clients()) do c:stop(true) end\r');
    await sleep(350);
    send('13Gzz0f.lCUpd');
    await visible('service.Upd');
    await visible('* Program.cs [C#]');
    await visible('UpdateInventoryAsync local');
    await wait('segunda sugerencia',()=>lines().some(s=>s.includes('UpdateStockAsync') && s.includes('local')),4000);
    assert(/⎇ main\* +\.NET 10\.0 *$/.test(row(height-1)) && !row(0).includes('main*'));
    assert(row(0).includes('Ctrl+P'));
    if(width===100) assert(row(0).includes('F2 Check… / Debug'));
    else assert(!row(0).includes('…'));
    assert(row(height-1).includes('.NET 10.0') && row(height-1).includes('INSERT'));
    if(width===52) assert(!/(?:38|48);2;/.test(stream));
    else assert(row(height-1).includes('UTF-8'));
    if(width===164){
      assert.equal(row(1).lastIndexOf('╭'),37);
      assert.equal(row(28).lastIndexOf('╭'),0);
      assert(row(29).includes('Salida de compilación'));
    }
    await sleep(300);
    console.log(lines().join('\n'));
    snapshot(id);
    send('\x05'+esc);
    await sleep(300);
    // Verify the positions from the rendered screen, not hard-coded hit boxes.
    const codeRow=lines().findIndex(s=>s.includes('await service.Upd'));
    click('await',codeRow,1);
    await wait('cursor',()=>/Ln 13, Col 10 | 13:10 /.test(row(height-1)),3500);
    for(const [label,y,page] of [
      ['Ctrl+P',0,'Búsqueda'],['F2',0,'Proyecto'],
      ['Salida',lines().findIndex(s=>s.includes('Salida')),'Salida']
    ]){
      click(label,y);
      await focus(page);
      send(esc);
      await focus('Editor');
    }
    if(width>=100){
      for(const label of ['Dependencias','NuGet']){
        click(label,lines().findIndex(s=>s.includes('[NuGet]')));
        await visible('‹ '+label);
        send(esc);
        await visible('Solución · Tab');
        send(esc);
        await focus('Editor');
      }
    }
    if(width===164) {
      send(esc+'j');
      await visible('Terminal ·');
      await focus('Terminal');
      assert(!lines().some(s=>s.includes('Salida de compilación')));
      await sleep(300);
      snapshot('terminal');
      send(esc+'j');
      await focus('Editor');
    }
    await ui.quit();
    console.log(id,'captura y clics OK');
  } catch(e) {
    console.error(lines().join('\n'));
    throw e;
  } finally {await ui.dispose();}
}
try {
  for(const k of Object.keys(process.env)) if(k.startsWith('GIT_')) delete process.env[k];
  Object.assign(process.env,{SHELL:'/bin/sh',PS1:'$ ',GIT_CONFIG_NOSYSTEM:'1',GIT_CONFIG_GLOBAL:'/dev/null',
    DOTNET_CLI_UI_LANGUAGE:'en-US',ASPNETCORE_URLS:'http://127.0.0.1:0',DOTNET_NOLOGO:'1'});
  mkdirSync(dest,{recursive:true});
  execFileSync('cc',[join(import.meta.dirname,'render.c'),'-lvterm','-o',renderer]);
  for(const [w,h] of [[164,38],[140,40],[100,30],[80,24],[52,12]]) await capture(w,h);
} finally {rmSync(tmp,{recursive:true,force:true,maxRetries:5});}
