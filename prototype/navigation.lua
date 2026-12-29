local api = vim.api
local channel
local conflict = {}
local groups = dofile(vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "groups.lua"))
local recovery = dofile(vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "recovery.lua"))
local function notify(event, payload)
  if channel then vim.rpcnotify(channel, event, payload) end
end

local symbols = dofile(vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "symbols.lua"))
api.nvim_create_autocmd({"BufEnter","WinEnter","TextChanged","TextChangedI","TextChangedP","FileType","LspAttach","LspDetach"}, {
  callback = function()
    if channel then symbols.refresh(notify) end
  end,
})

-- Ctrl+P belongs to Neovim while its completion menu is open.
local completing = false
api.nvim_create_autocmd({ "CompleteChanged", "CompleteDone", "InsertLeave" }, {
  callback = function(ev)
    local visible = ev.event == "CompleteChanged" and vim.fn.pumvisible() == 1
    if visible ~= completing then
      completing = visible
      notify("vv_completion", visible)
    end
  end,
})

local function tabs()
  local entries = {}
  local active = vim.b.visualvim_source or api.nvim_get_current_buf()
  for _, b in ipairs(vim.fn.getbufinfo({ buflisted = 1 })) do
    if vim.bo[b.bufnr].buftype == "" and (b.name ~= "" or b.changed == 1 or b.bufnr == active or #b.windows > 0) then
      table.insert(entries, {
        b.bufnr, b.name, b.changed == 1, b.bufnr == active,
        conflict[b.bufnr] or false, vim.bo[b.bufnr].filetype,
      })
    end
  end
  groups.update(entries)
  notify("vv_tabs", entries)
end

vim.opt.hidden = true
vim.opt.autoread = true
vim.opt.signcolumn = "yes"
vim.opt.laststatus = 0
-- The outer status bar already displays the mode and cursor position.
vim.opt.ruler = false
vim.opt.showmode = false
vim.opt.fillchars:append({ eob = " " })
vim.opt.statuscolumn = "%@v:lua.VisualVimGutter@%s%T%=%l "
function VisualVimGutter(_, clicks, button)
  if button ~= "l" or clicks ~= 1 then return end
  local mouse = vim.fn.getmousepos()
  if mouse.line < 1 or mouse.winid == 0 then return end
  api.nvim_win_call(mouse.winid, function()
    notify("vv_points", VisualVimBreakpoints(true, mouse.line))
  end)
end

-- Never accept a disk reload over unsaved local edits. Let the user inspect
-- the other version, including when a tool replaced the file atomically.
api.nvim_create_autocmd("FileChangedShell", {
  callback = function(ev)
    if vim.bo[ev.buf].modified or vim.v.fcs_reason == "deleted" then
      conflict[ev.buf] = true
      vim.v.fcs_choice = ""
      vim.schedule(tabs)
    else
      vim.v.fcs_choice = "reload"
    end
  end,
})
api.nvim_create_autocmd({"BufWritePost","BufReadPost","BufDelete"}, {
  callback = function(ev) conflict[ev.buf] = nil end,
})
api.nvim_create_autocmd("BufWritePost", {
  callback = function() notify("vv_git", true) end,
})
-- Retire a saved or discarded draft without waiting for the next timer tick.
api.nvim_create_autocmd({"BufWritePost", "BufDelete"}, {
  callback = function(ev)
    vim.schedule(function() recovery.retire(ev.buf, notify) end)
  end,
})
local tabs_pending = false
local function refresh_tabs()
  if tabs_pending then return end
  tabs_pending = true
  vim.schedule(function()
    tabs_pending = false
    tabs()
  end)
end
api.nvim_create_autocmd({"BufEnter","WinEnter","WinClosed","WinNew","BufAdd","BufDelete","BufFilePost","BufWritePost","BufReadPost","FileType"}, {
  callback = refresh_tabs,
})
if vim.fn.exists("##BufModifiedSet") == 1 then
  api.nvim_create_autocmd("BufModifiedSet", { callback = refresh_tabs })
else
  api.nvim_create_autocmd("OptionSet", { pattern = "modified", callback = refresh_tabs })
end

local previous_status, pending_status
local function refresh_status()
  if not channel or pending_status then return end
  pending_status = true
  vim.schedule(function()
    pending_status = false
    local bo = vim.bo
    local encoding = bo.fileencoding ~= "" and bo.fileencoding or vim.o.encoding
    local endings = { unix = "LF", dos = "CRLF", mac = "CR" }
    local status = {
      vim.fn.line("."), vim.fn.virtcol("."), bo.expandtab,
      bo.expandtab and vim.fn.shiftwidth() or bo.tabstop,
      encoding:upper() .. (bo.bomb and " BOM" or ""), endings[bo.fileformat],
    }
    if not vim.deep_equal(previous_status, status) then
      previous_status = status
      notify("vv_status", status)
    end
  end)
end
api.nvim_create_autocmd({"BufEnter","WinEnter","CursorMoved","CursorMovedI","TextChangedP","BufWritePost","BufReadPost"}, {
  callback = refresh_status,
})
api.nvim_create_autocmd("OptionSet", {
  pattern = {"expandtab","shiftwidth","tabstop","fileencoding","fileformat","bomb"},
  callback = refresh_status,
})

function VisualVimRestore(raw)
  local ok = pcall(function() groups.restore(vim.json.decode(raw)) end)
  tabs()
  notify("vv_restored", ok)
  refresh_status()
end


api.nvim_create_autocmd("VimLeavePre", {
  once = true, callback = function()
    notify("vv_session", vim.json.encode(groups.snapshot()))
  end,
})

api.nvim_create_autocmd("UIEnter", {
  callback = function()
    channel = vim.v.event.chan
    symbols.refresh(notify)
    local function ready() notify("vv_ready", true) end
    if vim.v.vim_did_enter == 1 then
      ready()
    else
      api.nvim_create_autocmd("VimEnter", { once = true, callback = ready })
    end
    refresh_status()
    vim.schedule(tabs)
    local timer = vim.uv.new_timer()
    timer:start(1000, 1000, vim.schedule_wrap(function()
      if vim.fn.mode() == "n" then vim.cmd("silent! checktime") end
      recovery.check(notify)
      notify("vv_refresh", true)
    end))
    api.nvim_create_autocmd("VimLeavePre", { once = true, callback = function() timer:close() end })
  end,
})

local function compare(buf)
  local path = api.nvim_buf_get_name(buf)
  if vim.fn.filereadable(path) ~= 1 then error("El archivo ya no existe en disco") end
  local disk = vim.fn.readfile(path)
  api.nvim_set_current_buf(buf)
  vim.cmd("diffthis")
  vim.cmd("rightbelow vnew")
  vim.b.visualvim_source = buf
  vim.bo.buftype = "nofile"
  vim.bo.bufhidden = "wipe"
  vim.bo.swapfile = false
  api.nvim_buf_set_lines(0, 0, -1, false, disk)
  vim.bo.modifiable = false
  vim.cmd("diffthis")
  vim.keymap.set("n", "q", "<Cmd>close<CR><Cmd>diffoff<CR>", {buffer = true})
end
api.nvim_create_user_command("CompararDisco", function() compare(api.nvim_get_current_buf()) end, {})

function VisualVimFile(action, target, line, column)
  if action == "group" then
    groups.command(target)
  elseif action == "open" then
    if vim.fn.filereadable(target) ~= 1 then error("No se puede leer el archivo") end
    local buf = vim.fn.bufadd(target)
    vim.fn.bufload(buf)
    vim.bo[buf].buflisted = true
    api.nvim_set_current_buf(buf)
    if line > 0 then
      api.nvim_win_set_cursor(0, {line, column})
      vim.cmd("normal! zz")
    end
  elseif action == "select" then
    api.nvim_set_current_buf(target)
  elseif action == "close_group" then
    -- Recheck each buffer at execution time, including changes since the last UI refresh.
    local active = api.nvim_get_current_buf()
    local skipped = 0
    local function close_clean(buf)
      if not api.nvim_buf_is_valid(buf) or not vim.bo[buf].buflisted then return end
      if groups.shared(buf) then return end
      if vim.bo[buf].buftype ~= "" or vim.bo[buf].modified or conflict[buf] or
          not pcall(api.nvim_buf_delete, buf, { force = false }) then
        skipped = skipped + 1
      end
    end
    for _, buf in ipairs(target) do
      if buf ~= active then close_clean(buf) end
    end
    if vim.tbl_contains(target, active) then close_clean(active) end
    refresh_tabs()
    if skipped > 0 then error("Se conservaron " .. skipped .. " pestañas que no se pudieron cerrar") end
    return
  elseif action == "close" then
    if vim.bo[target].modified then error("Guarda los cambios antes de cerrar la pestaña") end
    if not groups.detach(target) then api.nvim_buf_delete(target, {force = false}) end
  elseif action == "compare" then
    compare(target)
  end
  tabs()
end
