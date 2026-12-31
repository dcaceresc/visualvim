-- Entries: kind, name, first line, last line, parent type index, jump line.
local api = vim.api
local M = {}
local types = {class="Clase", interface="Interfaz", struct="Estructura", record="Registro", enum="Enum"}
local kinds = {[5]="Clase",[10]="Enum",[11]="Interfaz",[23]="Estructura",
  [6]="Método",[7]="Propiedad",[9]="Constructor",[12]="Función"}
function M.from_server(items)
  local out = {}
  local function visit(nodes, parent)
    for _, node in ipairs(nodes) do
      local kind, owner = kinds[node.kind], parent
      local range = node.range or (node.location and node.location.range)
      if kind and range then
        local jump = (node.selectionRange or range).start.line + 1
        local is_type = node.kind == 5 or node.kind == 10 or node.kind == 11 or node.kind == 23
        table.insert(out, {kind, node.name, range.start.line + 1, range["end"].line + 1,
          is_type and 0 or parent, jump})
        if is_type then owner = #out end
      end
      if type(node.children) == "table" then visit(node.children, owner) end
    end
  end
  visit(items, 0)
  return out
end

-- Ignore delimiters in comments and literals before matching declaration headers.
local function clean(line, state)
  local parts, pos = {}, 1
  while pos <= #line do
    if state then
      local _, last = line:find(state, pos, true)
      if not last then break end
      pos, state = last + 1, nil
    else
      local i = line:find("[/'\"]",pos)
      if not i then table.insert(parts,line:sub(pos)); break end
      table.insert(parts,line:sub(pos,i-1))
      local pair = line:sub(i,i+1)
      if pair == "//" then break
      elseif pair == "/*" then state, pos = "*/", i+2
      elseif line:sub(i,i+2) == '"""' then state, pos = '"""', i+3
      elseif line:sub(i,i) == "/" then pos = i+1
      elseif line:sub(i-1,i) == '@"' then state, pos = '"', i+1
      else
        local delim = line:sub(i,i)
        pos = i+1
        while pos <= #line do
          local c = line:sub(pos,pos)
          pos = pos+1
          if c == delim then break end
          if c == "\\" then pos = pos+1 end
        end
      end
    end
  end
  return table.concat(parts," "), state
end

function M.scan(lines)
  local out, stack, header, start, state = {}, {}, "", 1, nil
  local function declaration(delim)
    local parent = stack[#stack]
    if parent == -1 then parent = nil end
    if parent == 0 or (parent and out[parent][5] ~= 0) then return end
    local text = vim.trim(header:gsub("%b[]"," "):gsub("%s+"," "))
    if text:match("^namespace%s") then return -1 end
    local keyword, id, name
    for token in text:gmatch("%a+") do
      if types[token] then
        local candidate = text:match("%f[%a]"..token.."%s+([@%w_\128-\255]+)")
        if candidate then keyword, id=token,candidate; break end
      end
    end
    local kind
    if types[keyword] then
      kind, name, parent = types[keyword], id, 0
      if name=="class" or name=="struct" then name=text:match(name.."%s+([@%w_\128-\255]+)") end
    elseif parent then
      local signature = vim.trim((text:match("^(.-)=>") or text):gsub("%b<>",""))
      if signature:find("=",1,true) and not signature:find("%(") then return end
      local before = signature:match("^(.-)%(")
      if before then
        if before:find("=",1,true) then return end
        name = before:match("([@%w_\128-\255]+)%s*$")
        kind = name == out[parent][2] and "Constructor" or "Método"
      elseif delim=="{" or text:find("=>",1,true) then
        name = signature:match("([@%w_\128-\255]+)%s*$")
        kind = "Propiedad"
      end
    end
    if kind and name then
      table.insert(out,{kind,name,start,#lines,parent,start})
      return #out
    end
  end
  for n,line in ipairs(lines) do
    local text
    text, state = clean(line,state)
    if not text:match("^%s*#") then
      for part, delim in (text.."\n"):gmatch("([^{};\n]*)([{};\n])") do
        if header=="" and part:find("%S") then start=n end
        if part:find("%S") and #header<4096 then header=header.." "..part end
        if delim=="}" then
          local idx = table.remove(stack)
          if idx and idx>0 then out[idx][4]=n end
        elseif delim=="{" or delim==";" then
          local idx = declaration(delim)
          if delim=="{" then table.insert(stack,idx or 0)
          elseif idx and idx>0 then out[idx][4]=n end
        end
        if delim~="\n" then header="" end
      end
    end
  end
  return out
end

local revision, displayed = 0, nil
function M.refresh(notify)
  revision = revision + 1
  local request, buf = revision, api.nvim_get_current_buf()
  local tick = api.nvim_buf_get_changedtick(buf)
  local function publish(items, server)
    notify("vv_symbols", {buf,tick,items,api.nvim_win_get_cursor(0)[1],server or false})
  end
  if displayed and displayed ~= buf then
    publish({})
    displayed = nil
  end
  if vim.bo.filetype ~= "cs" or vim.bo.buftype ~= "" then
    if displayed then publish({}); displayed = nil end
    return
  end
  displayed = buf
  local function current()
    return request==revision and api.nvim_get_current_buf()==buf and api.nvim_buf_get_changedtick(buf)==tick
  end
  vim.defer_fn(function()
    if not current() then return end
    local local_items = {}
    if api.nvim_buf_line_count(buf)<=10000 and api.nvim_buf_get_offset(buf,api.nvim_buf_line_count(buf))<=1048576 then
      local_items = M.scan(api.nvim_buf_get_lines(buf,0,-1,false))
    end
    publish(local_items)
    local method="textDocument/documentSymbol"
    local client = vim.lsp.get_clients({bufnr=buf,method=method})[1]
    if client then
      client:request(method,{textDocument=vim.lsp.util.make_text_document_params(buf)},function(err,result)
        if not err and current() and type(result)=="table" then
          local items=M.from_server(result)
          if #items>0 then publish(items, true) end
        end
      end,buf)
    end
  end,160)
end

function VisualVimJump(buf,tick,line)
  if api.nvim_get_current_buf()~=buf or api.nvim_buf_get_changedtick(buf)~=tick then
    error(vim.g.visualvim_english and "The document changed. Select the symbol again" or "El documento cambió. Vuelve a elegir el símbolo")
  end
  api.nvim_win_set_cursor(0,{line,0})
  vim.cmd("normal! ^zz")
end
return M
