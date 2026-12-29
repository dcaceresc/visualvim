vim.opt.number = true
vim.opt.mouse = "a"
vim.opt.termguicolors = true
vim.opt.completeopt = { "menu", "menuone", "noselect" }
vim.opt.shortmess:append("I")
vim.keymap.set({ "n", "i" }, "<C-s>", "<Cmd>update<CR>")

local server = vim.fn.exepath("roslyn-language-server")
if server == "" then
  server = vim.fs.joinpath(vim.fn.expand("~"), ".dotnet", "tools", "roslyn-language-server")
end
vim.api.nvim_create_autocmd("FileType", {
  pattern = "cs",
  callback = function(event)
    if vim.fn.executable(server) == 0 then
      vim.notify("Roslyn no disponible", vim.log.levels.WARN)
      return
    end
    local root = vim.fs.root(event.buf, function(name)
      return name:match("%.slnx?$") or name:match("%.csproj$")
    end)
    if not root then return end
    vim.lsp.start({
      name = "roslyn",
      cmd = { server, "--stdio", "--autoLoadProjects" },
      root_dir = root,
      handlers = { ["workspace/projectInitializationComplete"] = function() return vim.NIL end },
      on_attach = function(client, buf)
        vim.lsp.completion.enable(true, client.id, buf, { autotrigger = true })
        vim.keymap.set("i", "<C-Space>", vim.lsp.completion.get, { buffer = buf })
        vim.keymap.set("n", "<F12>", vim.lsp.buf.definition, { buffer = buf })
      end,
    })
  end,
})

-- Marks move with edited lines. The Rust host asks for a fresh snapshot before F5.
local marks = vim.api.nvim_create_namespace("visualvim.breakpoints")
local current = vim.api.nvim_create_namespace("visualvim.current")
local original, stopped_buf

function VisualVimBreakpoints(toggle, line)
  if toggle then
    local row = (line or vim.api.nvim_win_get_cursor(0)[1]) - 1
    local found = vim.api.nvim_buf_get_extmarks(0, marks, {row, 0}, {row, -1}, {})
    if #found > 0 then
      vim.api.nvim_buf_del_extmark(0, marks, found[1][1])
    elseif vim.api.nvim_buf_get_name(0) ~= "" then
      vim.api.nvim_buf_set_extmark(0, marks, row, 0, {
        sign_text = "●", sign_hl_group = "DiagnosticError", priority = 200,
      })
    end
  end
  local points = {}
  for _, buf in ipairs(vim.api.nvim_list_bufs()) do
    if vim.api.nvim_buf_is_loaded(buf) then
      local file = vim.api.nvim_buf_get_name(buf)
      for _, mark in ipairs(vim.api.nvim_buf_get_extmarks(buf, marks, 0, -1, {})) do
        table.insert(points, {file, mark[2]+1})
      end
    end
  end
  return points
end

function VisualVimDebugCursor(action, file, line)
  if stopped_buf and vim.api.nvim_buf_is_valid(stopped_buf) then
    vim.api.nvim_buf_clear_namespace(stopped_buf, current, 0, -1)
  end
  stopped_buf = nil
  if action == "restore" then
    local old = original
    original = nil
    if old and vim.api.nvim_win_is_valid(old.win) and vim.api.nvim_buf_is_valid(old.buf) then
      vim.api.nvim_win_set_buf(old.win, old.buf)
      vim.api.nvim_win_call(old.win, function() vim.fn.winrestview(old.view) end)
    end
  elseif action == "at" and vim.fn.filereadable(file) == 1 then
    original = original or {win = vim.api.nvim_get_current_win(), buf = vim.api.nvim_get_current_buf(), view = vim.fn.winsaveview()}
    stopped_buf = vim.fn.bufadd(file)
    vim.fn.bufload(stopped_buf)
    vim.api.nvim_win_set_buf(0, stopped_buf)
    vim.api.nvim_win_set_cursor(0, {line, 0})
    vim.api.nvim_buf_set_extmark(stopped_buf, current, line-1, 0, {
      line_hl_group = "Visual", sign_text = "▶", sign_hl_group = "DiagnosticWarn", priority = 220,
    })
    vim.cmd("normal! zz")
  end
end

-- The embedded UI is the sole owner of these notifications.
if vim.env.VISUALVIM_UI == "1" then
  dofile(vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "navigation.lua"))
end
