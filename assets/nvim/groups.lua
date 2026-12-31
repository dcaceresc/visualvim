-- A group is a normal editing window. Floating menus and disk comparisons
-- never own documents. Buffer contents and cursor positions stay in Neovim.
local api = vim.api
local groups = {}
local M = {}

local function windows()
  local result = {}
  for _, win in ipairs(api.nvim_tabpage_list_wins(0)) do
    local buf = api.nvim_win_get_buf(win)
    if api.nvim_win_get_config(win).relative == "" and vim.bo[buf].buftype == "" then
      table.insert(result, win)
    end
  end
  return result
end

local function focused(wins)
  local current = api.nvim_get_current_win()
  if vim.tbl_contains(wins, current) then return current end
  for _, win in ipairs(wins) do
    if api.nvim_win_get_buf(win) == vim.b.visualvim_source then return win end
  end
  return wins[1]
end

function M.update(entries)
  local wins = windows()
  local current = focused(wins)
  if not current then return end
  local listed, assigned = {}, {}
  for _, entry in ipairs(entries) do listed[entry[1]] = true end
  for win in pairs(groups) do
    if not api.nvim_win_is_valid(win) then groups[win] = nil end
  end
  for index, win in ipairs(wins) do
    local group = groups[win] or {}
    groups[win] = group
    group[api.nvim_win_get_buf(win)] = true
    for buf in pairs(group) do
      if listed[buf] then assigned[buf] = true else group[buf] = nil end
    end
    local bar = ""
    if #wins > 1 then
      local mark = win == current and "%#TabLineSel# > " or "%#TabLine#   "
      bar = mark .. "Grupo " .. index .. " · %t %m%=%*"
    end
    if vim.wo[win].winbar ~= bar then vim.wo[win].winbar = bar end
  end
  for _, entry in ipairs(entries) do
    local buf = entry[1]
    -- Adopt orphaned documents when a window closes.
    if not assigned[buf] then groups[current][buf] = true end
    entry[7] = groups[current][buf] or false
  end
  return #wins
end

function M.command(action)
  local wins = windows()
  local current = focused(wins)
  if not current or current ~= api.nvim_get_current_win() or vim.wo.diff then
    error(vim.g.visualvim_english and "Return to the editor before changing groups" or "Vuelve al editor antes de cambiar los grupos")
  end
  if action == "vertical" or action == "horizontal" then
    local vertical = action == "vertical"
    if (vertical and api.nvim_win_get_width(current) < 41)
        or (not vertical and api.nvim_win_get_height(current) < 9) then
      error(vim.g.visualvim_english and "Enlarge the editor to split this group" or "Amplía el editor para dividir este grupo")
    end
    if vertical then vim.cmd("rightbelow vsplit") else vim.cmd("rightbelow split") end
  elseif action == "equal" then
    vim.cmd("wincmd =")
  elseif #wins < 2 then
    error(vim.g.visualvim_english and "Only one editor group is open" or "Solo hay un grupo de editor")
  elseif action == "hide" then
    vim.cmd("hide")
  else
    for i, win in ipairs(wins) do
      if win == current then
        local delta = action == "previous" and -1 or 1
        api.nvim_set_current_win(wins[(i - 1 + delta) % #wins + 1])
        break
      end
    end
  end
end

-- Keep other groups intact on a bulk close, even for hidden tabs.
function M.shared(buf)
  local wins = windows()
  local current = focused(wins)
  for _, win in ipairs(wins) do
    if win ~= current and (api.nvim_win_get_buf(win) == buf or (groups[win] and groups[win][buf])) then
      return true
    end
  end
  return false
end

function M.detach(buf)
  if not M.shared(buf) then return false end
  local win = api.nvim_get_current_win()
  local group = groups[win]
  if not group or not group[buf] then error(vim.g.visualvim_english and "The document belongs to another group" or "El documento pertenece a otro grupo") end
  if api.nvim_win_get_buf(win) == buf then
    local replacement
    for _, id in ipairs(api.nvim_list_bufs()) do
      if id ~= buf and group[id] and vim.bo[id].buflisted then
        replacement = id
        break
      end
    end
    if replacement then api.nvim_win_set_buf(win, replacement) else vim.cmd("hide") end
  end
  group[buf] = nil
  return true
end
function M.snapshot()
  local wins = windows()
  local views = {}
  for _, win in ipairs(wins) do
    local members = {}
    for buf in pairs(groups[win] or {}) do table.insert(members, buf) end
    views[tostring(win)] = {
      buf = api.nvim_win_get_buf(win), tabs = members,
      cursor = api.nvim_win_get_cursor(win),
      width = api.nvim_win_get_width(win), height = api.nvim_win_get_height(win),
    }
  end
  return {
    layout = vim.fn.winlayout(), active = focused(wins), windows = views,
    columns = vim.o.columns, lines = vim.o.lines,
  }
end

-- Rebuild only ordinary windows. Saved data is never evaluated as Ex commands.
function M.restore(session)
  local original = api.nvim_get_current_win()
  local requested = api.nvim_get_current_buf()
  local explicit = api.nvim_buf_get_name(requested) ~= ""
  if vim.bo[requested].modified or #windows() ~= 1 then return end
  local buffers, first = {}, nil
  for _, tab in ipairs(session.tabs) do
    local buf = vim.fn.bufadd(tab[2])
    if buf > 0 and pcall(vim.fn.bufload, buf) and api.nvim_buf_is_loaded(buf) then
      vim.bo[buf].buflisted = true
      buffers[tab[1]] = buf
      first = first or buf
    end
  end
  if not first then return end
  local views = session.views
  local function prune(node)
    if type(node) ~= "table" then return end
    if node[1] == "leaf" then
      local view = views.windows[tostring(node[2])]
      if not view then return end
      local members, buf = {}, buffers[view.buf]
      for _, id in ipairs(view.tabs) do
        if buffers[id] then
          members[buffers[id]] = true
          buf = buf or buffers[id]
        end
      end
      if buf then return { id = node[2], view = view, buf = buf, members = members } end
    elseif node[1] == "row" or node[1] == "col" then
      local children = {}
      for _, child in ipairs(node[2]) do
        local part = prune(child)
        if part then table.insert(children, part) end
      end
      if #children == 1 then return children[1] end
      if #children > 1 then return { vertical = node[1] == "row", children = children } end
    end
  end
  local active, preferred
  local sizes = {}
  local function build(node, win)
    api.nvim_set_current_win(win)
    if node.children then
      local siblings = { win }
      for i = 2, #node.children do
        local cmd = node.vertical and "rightbelow vsplit" or "rightbelow split"
        if not pcall(vim.cmd, cmd) then break end
        siblings[i] = api.nvim_get_current_win()
      end
      for i, sibling in ipairs(siblings) do build(node.children[i], sibling) end
      return
    end
    groups[win] = node.members
    api.nvim_win_set_buf(win, node.buf)
    if node.id == views.active then active = win end
    if node.buf == requested and (not preferred or active == win) then preferred = win end
    if buffers[node.view.buf] == node.buf then
      local cursor = node.view.cursor
      local line = math.max(1, math.min(cursor[1], api.nvim_buf_line_count(node.buf)))
      api.nvim_win_set_cursor(win, {line, math.max(0, cursor[2])})
    end
    sizes[win] = node.view
  end
  local tree = prune(views.layout)
  if tree then build(tree, original) else api.nvim_win_set_buf(original, first) end
  if views.columns == vim.o.columns and views.lines == vim.o.lines then
    for win, view in pairs(sizes) do
      pcall(api.nvim_win_set_width, win, view.width)
      pcall(api.nvim_win_set_height, win, view.height)
    end
  else
    vim.cmd("wincmd =")
  end
  api.nvim_set_current_win(preferred or active or original)
  if explicit and not preferred then api.nvim_set_current_buf(requested) end
end

return M
