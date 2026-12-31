-- Neovim owns the view, including folds, wrapped lines and group headers.
local api = vim.api
local marks = api.nvim_create_namespace("visualvim.breakpoints")
local pending, previous, cache

local function snapshot()
  if not vim.g.visualvim_codemap then return {} end
  local win, buf = api.nvim_get_current_win(), api.nvim_get_current_buf()
  local w = vim.fn.getwininfo(win)[1]
  if not w or vim.bo.buftype ~= "" or w.width < 32 or w.height < 4
      or api.nvim_win_get_config(win).relative ~= "" then return {} end
  local count = api.nvim_buf_line_count(buf)
  local function project(line)
    line = math.max(1, math.min(line, count))
    return math.floor((line - 1) * (w.height - 1) / math.max(1, count - 1) + 0.5)
  end
  -- Reuse the compressed marks when only the viewport moves.
  if not cache or cache.buf ~= buf or cache.height ~= w.height or cache.count ~= count then
    local rows = {}
    for i = 1, w.height do rows[i] = 0 end
    local function add(line, flag)
      local i = project(line) + 1
      if rows[i] then rows[i] = bit.bor(rows[i], flag) end
    end
    for _, d in ipairs(vim.diagnostic.get(buf)) do
      if d.severity == vim.diagnostic.severity.ERROR then add(d.lnum + 1, 1)
      elseif d.severity == vim.diagnostic.severity.WARN then add(d.lnum + 1, 2) end
    end
    for _, mark in ipairs(api.nvim_buf_get_extmarks(buf, marks, 0, -1, {})) do
      add(mark[2] + 1, 4)
    end
    cache = {buf=buf, height=w.height, count=count, rows=rows}
  end
  return {win, buf, w.wincol - 1 + w.width, w.winrow - 1 + w.winbar,
          project(w.topline), project(w.botline), cache.rows}
end

function VisualVimMapJump(win, buf, offset, last)
  if api.nvim_get_current_win() ~= win or api.nvim_get_current_buf() ~= buf then return end
  local line = 1 + math.floor(offset * (api.nvim_buf_line_count(buf) - 1) / last + 0.5)
  api.nvim_win_set_cursor(win, {line, 0})
  vim.cmd("normal! zvzz")
end

return function(notify)
  local function refresh()
    if pending then return end
    pending = true
    vim.schedule(function()
      pending = false
      local view = snapshot()
      if not vim.deep_equal(previous, view) then
        notify("vv_map", view)
        previous = view
      end
    end)
  end
  api.nvim_create_autocmd({"UIEnter","VimEnter","WinEnter","WinScrolled","WinResized",
    "VimResized","BufEnter","WinClosed"}, {callback=refresh})
  function VisualVimMapChanged()
    cache = nil
    refresh()
  end
  api.nvim_create_autocmd({"DiagnosticChanged","TextChanged","TextChangedI","TextChangedP",
    "BufReadPost"}, {callback=VisualVimMapChanged})
end
