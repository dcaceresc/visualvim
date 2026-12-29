local api = vim.api
local channel
local conflict = {}
local function notify(event, payload)
  if channel then vim.rpcnotify(channel, event, payload) end
end

local function tabs()
  local entries = {}
  for _, b in ipairs(vim.fn.getbufinfo({ buflisted = 1 })) do
    if vim.bo[b.bufnr].buftype == "" and (b.name ~= "" or b.changed == 1 or b.bufnr == api.nvim_get_current_buf()) then
      table.insert(entries, { b.bufnr, b.name, b.changed == 1, b.bufnr == api.nvim_get_current_buf(), conflict[b.bufnr] or false })
    end
  end
  notify("vv_tabs", entries)
end

vim.opt.hidden = true
vim.opt.autoread = true
vim.opt.signcolumn = "yes"
vim.opt.laststatus = 0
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
api.nvim_create_autocmd({"BufEnter","BufAdd","BufDelete","BufFilePost","BufModifiedSet","BufWritePost","BufReadPost"}, {
  callback = function() vim.schedule(tabs) end,
})

api.nvim_create_autocmd("UIEnter", {
  callback = function()
    channel = vim.v.event.chan
    vim.schedule(tabs)
    local timer = vim.uv.new_timer()
    timer:start(1000, 1000, vim.schedule_wrap(function()
      if vim.fn.mode() == "n" then vim.cmd("silent! checktime") end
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
  if action == "open" then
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
  elseif action == "close" then
    if vim.bo[target].modified then error("Guarda los cambios antes de cerrar la pestaña") end
    api.nvim_buf_delete(target, {force = false})
  elseif action == "compare" then
    compare(target)
  end
  tabs()
end
