local completion
vim.opt.number = true
vim.opt.mouse = "a"
vim.opt.termguicolors = true
if vim.env.VISUALVIM_UI == "1" and vim.env.VISUALVIM_COLORS then
  local studio, tui = false, false
  function VisualVimTheme(config)
    local theme = vim.json.decode(config)
    if (studio and not theme.studio) or (tui and not theme.tui) then
      vim.cmd.colorscheme("default")
    end
    studio, tui = theme.studio, theme.tui
    vim.opt.cursorlineopt = theme.tui and "both" or "number"
    -- Changing background first lets Neovim rebuild its own syntax groups.
    if vim.o.background ~= theme.background then
      vim.o.background = theme.background
    end
    for name, attrs in pairs(theme.groups) do
      vim.api.nvim_set_hl(0, name, attrs)
    end
  end
  VisualVimTheme(vim.env.VISUALVIM_COLORS)
  vim.env.VISUALVIM_COLORS = nil
  vim.opt.cursorline = true
  function VisualVimOptions(raw, colors)
    if colors then VisualVimTheme(colors) end
    local prefs = vim.json.decode(raw)
    local english = prefs.language == "en"
    if completion and english ~= vim.g.visualvim_english then completion.bind_keys(english) end
    vim.g.visualvim_english = english
    for _, key in ipairs({"number", "relativenumber", "wrap", "list", "cursorline"}) do
      vim.opt_global[key] = prefs[key]
      for _, win in ipairs(vim.api.nvim_list_wins()) do
        if vim.api.nvim_win_get_config(win).relative == "" then
          vim.wo[win][key] = prefs[key]
        end
      end
    end
    vim.g.visualvim_codemap = prefs.codemap
    if VisualVimMapChanged then VisualVimMapChanged() end
    vim.g.visualvim_recovery = prefs.recovery and not vim.env.VISUALVIM_NO_RECOVERY
    vim.g.visualvim_backup_interval = prefs.interval
  end
  if vim.env.VISUALVIM_OPTIONS then
    VisualVimOptions(vim.env.VISUALVIM_OPTIONS)
    vim.env.VISUALVIM_OPTIONS = nil
  end
else
  vim.api.nvim_set_hl(0, "VisualVimPending", { link = "DiagnosticWarn" })
  vim.api.nvim_set_hl(0, "VisualVimBreakpoint", { link = "DiagnosticError" })
  vim.api.nvim_set_hl(0, "VisualVimPause", { link = "DiagnosticWarn" })
  vim.api.nvim_set_hl(0, "VisualVimPausedLine", { link = "CursorLine" })
end
vim.opt.completeopt = { "menu", "menuone", "noselect" }
vim.opt.shortmess:append("I")
vim.keymap.set({ "n", "i" }, "<C-s>", "<Cmd>update<CR>")

completion = dofile(vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "completion.lua"))
completion.bind_keys(vim.g.visualvim_english)
local server = vim.env.VISUALVIM_ROSLYN or vim.fn.exepath("roslyn-language-server")
if server == "" then
  local name = vim.fn.has("win32") == 1 and "roslyn-language-server.exe" or "roslyn-language-server"
  server = vim.fs.joinpath(vim.env.DOTNET_CLI_HOME or vim.fn.expand("~"), ".dotnet", "tools", name)
end
vim.api.nvim_create_autocmd("FileType", {
  pattern = "cs",
  callback = function(event)
    if vim.fn.executable(server) == 0 then return end
    local root = vim.fs.root(event.buf, function(name)
      name = name:lower()
      return name:match("%.slnx?$") or name:match("%.csproj$")
    end)
    if not root then return end
    vim.lsp.start({
      name = "roslyn",
      cmd = { server, "--stdio", "--autoLoadProjects" },
      root_dir = root,
      handlers = { ["workspace/projectInitializationComplete"] = function() return vim.NIL end },
      on_attach = function(client, buf)
        vim.lsp.completion.enable(true, client.id, buf, {
          autotrigger = true, convert = completion.convert,
        })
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
        sign_text = "○", sign_hl_group = "VisualVimPending", priority = 200,
      })
    end
  end
  if toggle and VisualVimMapChanged then VisualVimMapChanged() end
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

function VisualVimVerified(verified)
  for _, buf in ipairs(vim.api.nvim_list_bufs()) do
    if vim.api.nvim_buf_is_loaded(buf) then
      local lines = verified[vim.api.nvim_buf_get_name(buf)] or {}
      for _, mark in ipairs(vim.api.nvim_buf_get_extmarks(buf, marks, 0, -1, {})) do
        local ok = vim.tbl_contains(lines, mark[2] + 1)
        vim.api.nvim_buf_set_extmark(buf, marks, mark[2], mark[3], {
          id = mark[1], priority = 200, sign_text = ok and "●" or "○",
          sign_hl_group = ok and "VisualVimBreakpoint" or "VisualVimPending",
        })
      end
    end
  end
end

function VisualVimDebugCursor(action, file, line)
  if action == "inspect" then
    if vim.fn.filereadable(file) == 1 then
      local buf = vim.fn.bufadd(file)
      vim.fn.bufload(buf)
      vim.bo[buf].buflisted = true
      vim.api.nvim_win_set_buf(0, buf)
      vim.api.nvim_win_set_cursor(0, {line, 0})
      vim.cmd("normal! zz")
    end
    return
  end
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
    vim.bo[stopped_buf].buflisted = true
    vim.api.nvim_win_set_buf(0, stopped_buf)
    vim.api.nvim_win_set_cursor(0, {line, 0})
    vim.api.nvim_buf_set_extmark(stopped_buf, current, line-1, 0, {
      line_hl_group = "VisualVimPausedLine", sign_text = "▶", sign_hl_group = "VisualVimPause", priority = 220,
    })
    vim.cmd("normal! zz")
  end
end

-- The embedded UI is the sole owner of these notifications.
if vim.env.VISUALVIM_UI == "1" then
  dofile(vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "navigation.lua"))
end
