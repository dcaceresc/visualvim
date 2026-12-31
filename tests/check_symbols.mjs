// Exercise C# navigation without installing a language server.
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync, writeFileSync, readFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {openEditor} from './test_terminal.mjs';

// Check nested LSP ranges, delayed results and stale jumps in a real Neovim.
execFileSync('nvim',['--clean','--headless','-i','NONE','-l','-'],{cwd:join(import.meta.dirname, '..', 'assets', 'nvim'),input:`
local api = vim.api
local symbols = dofile("symbols.lua")
vim.bo.filetype = "cs"
api.nvim_buf_set_lines(0,0,-1,false,{"class Example {", "  void Test() {}", "}"})
local function range(a,b) return {start={line=a},["end"]={line=b}} end
local reply
local get_clients = vim.lsp.get_clients
vim.lsp.get_clients=function()
  return {{request=function(_,method,params,cb)
    assert(method=="textDocument/documentSymbol")
    reply=cb
  end}}
end
local result
symbols.refresh(function(_,data) result=data end)
assert(vim.wait(1500,function() return reply~=nil end))
vim.lsp.get_clients = get_clients
local sample={{kind=5,name="ServerType",range=range(0,2),children={
  {kind=6,name="Test()",range=range(0,1),selectionRange=range(1,1)}
}}}
reply(nil,sample)
assert(result[3][1][2]=="ServerType" and result[3][2][5]==1 and result[3][2][6]==2)
VisualVimJump(result[1],result[2],result[3][2][6])
assert(api.nvim_win_get_cursor(0)[1]==2)
api.nvim_buf_set_lines(0,0,0,false,{"// edited"})
reply(nil,{{kind=5,name="Late",range=range(0,2)}})
assert(result[3][1][2]=="ServerType")
assert(not pcall(VisualVimJump,result[1],result[2],1))
`});

const esc = '\x1b';
const source = [
  'namespace Demo {',
  '  public class Account {',
  '    public string Name { get; set; }',
  '    // class Ignored { }',
  '    public void Save() {',
  '      var text = "}";',
  '      Ping();',
  '    }',
  '    /* public int Hidden { get; } */',
  '    public int Count => 42;',
  '  }',
  '  public record Order(int Id) {',
  '    public bool Done() => true;',
  '  }',
  '}',
].join('\n')+'\n';

async function check(width,height,noColor) {
  const dir=mkdtempSync(join(tmpdir(),'vv-symbols-'));
  const src=join(dir,'Account.cs');
  writeFileSync(src,source);
  writeFileSync(join(dir,'notes.txt'),'plain_text\n');
  const ui=openEditor(dir,src,{width,height,noColor});
  const {wait,row,send,expect}=ui;
  const y=width>=100 ? 3 : 2;
  const bar=()=>row(y);
  const lines=()=>Array.from({length:height},(_,i)=>row(i));
  const click=(x,y)=>{
    assert(x>=0 && y>=0);
    const point=esc+'[<0;'+(x+1)+';'+(y+1);
    send(point+'M'+point+'m');
  };
  const at=(n,kind,name)=>wait('línea '+n+' '+name,()=>row(height-1).includes('Ln '+n+',') &&
    bar().includes(kind+'  '+name),5000);
  try {
    await expect('Miembros',6000);
    await wait('primera línea y destino del clic',()=>row(y+1).includes('namespace Demo') &&
      row(y+6).includes('var text'),4000);
    click(row(y+6).indexOf('var text'),y+6);
    await at(6,'Método','Save');
    assert(bar().includes('Clase  Account'));
    click(bar().indexOf('Save'),y);
    await expect('Miembros · Alt+N',4000);
    assert(!lines().some(s=>/Propiedad  Hidden|Método  Ping|Método  Done/.test(s)));
    const n=lines().findIndex(s=>s.includes('Propiedad  Name'));
    click(row(n).indexOf('Propiedad  Name'),n);
    await at(3,'Propiedad','Name');
    send(esc+'c');
    await expect('Tipos · Alt+C',4000);
    assert(!lines().some(s=>s.includes('Clase  Ignored')));
    send('ord\r');
    await at(12,'Registro','Order');
    send(esc+'n');
    await expect('Método  Done',4000);
    send('\r');
    await at(13,'Método','Done');
    send(esc+'c');
    await expect('Tipos · Alt+C',4000);
    send('\t');
    await expect('Miembros · Alt+N',4000);
    send('zzz');
    await expect('Sin coincidencias',4000);
    send(esc);
    await expect(' NORMAL ',4000);
    send(':13s/Done/Ready/\r');
    await at(13,'Método','Ready');
    send(':edit notes.txt\r');
    await wait('ocultar barra en texto',()=>bar().includes('plain_text'),5000);
    send(':buffer Account.cs\r');
    await wait('recuperar barra',()=>bar().includes('Registro  Order'),5000);
    send(esc+',');
    await expect('Buscar opciones',4000);
    send('navegacion'+esc+'[C\r');
    await wait('ocultar barra',()=>row(height-1).includes(' NORMAL ') && !bar().includes('▾'),4000);
    send(esc+'c');
    await expect('Tipos · Alt+C',4000);
    send(esc);
    await expect(' NORMAL ',4000);
    assert.equal(readFileSync(src,'utf8'),source);
    await ui.quit();
    console.log(width+'x'+height,'tipos, métodos, propiedades, ratón y actualización OK');
  } finally {
    await ui.dispose();
    rmSync(dir,{recursive:true,force:true,maxRetries:5});
  }
}
await Promise.all([check(145,45,''),check(80,24,'1')]);
