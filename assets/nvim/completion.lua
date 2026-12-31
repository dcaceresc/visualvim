-- Neovim owns insertion, filtering and popup placement within the editor grid.
vim.opt.pumheight = 8
vim.opt.pumwidth = 28
vim.opt.pummaxwidth = 76
-- A frame can consume both available rows in a short editor.
local function popup_border()
  vim.opt.pumborder = vim.api.nvim_win_get_height(0) < 9 and "none" or "rounded"
end
popup_border()
vim.api.nvim_create_autocmd({"VimResized", "WinResized", "WinEnter", "InsertEnter"}, {
  callback = popup_border,
})
vim.opt.completeitemalign = { "kind", "abbr", "menu" }

local icons = {
  Method = "◇", Function = "◇", Constructor = "◇", Class = "C", Struct = "S",
  Interface = "I", Module = "▤", Property = "◆", Field = "▪", Variable = "·",
  Enum = "E", EnumMember = "▪", Keyword = "K", Constant = "#", Event = "!",
  Snippet = "{}", File = "▤", Folder = "▰", TypeParameter = "T",
}

local function convert(item)
  local kind = vim.lsp.protocol.CompletionItemKind[item.kind or 1]
  -- Keep Neovim's original word, snippet, edits and LSP metadata intact.
  return { kind = icons[kind] or "·", kind_hlgroup = "" }
end

-- Load the C# extension after Neovim's built-in syntax file.
vim.opt.runtimepath:append(vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "after"))

local function has_server()
  return #vim.lsp.get_clients({ bufnr = 0, method = "textDocument/completion" }) > 0
end

-- A bounded lexical fallback for C# files outside a project or without Roslyn.
local function local_items(manual)
  local row, col = unpack(vim.api.nvim_win_get_cursor(0))
  local prefix = vim.api.nvim_get_current_line():sub(1, col):match("[%a_][%w_]*$") or ""
  if not manual and #prefix < 3 then return end
  local start = col - #prefix + 1
  if not manual then
    local group = vim.fn.synIDattr(vim.fn.synIDtrans(vim.fn.synID(row, start, 1)), "name")
    if group == "Comment" or group == "String" or group == "Character" then return end
  end

  local needle, seen, items = prefix:lower(), {}, {}
  local function add(word, kind)
    if word == prefix or seen[word] or word:sub(1, #prefix):lower() ~= needle then return end
    seen[word] = true
    items[#items + 1] = { word = word, kind = kind, menu = "local", icase = 1 }
  end
  local lines = vim.api.nvim_buf_get_lines(0, math.max(0, row - 201), row + 200, false)
  for _, line in ipairs(lines) do
    if #line <= 4096 then
      for word, call in line:gmatch("([%a_][%w_]*)%s*(%(?)") do
        add(word, call == "(" and icons.Method or icons.Variable)
        if #items >= 80 then break end
      end
    end
    if #items >= 80 then break end
  end
  if #items > 0 then
    table.sort(items, function(a, b) return a.word < b.word end)
    vim.fn.complete(start, items)
  end
end

-- Cancellation and acceptance can fire TextChangedI too. Only start a new
-- completion after the user has typed an identifier character.
vim.api.nvim_create_autocmd("InsertCharPre", {
  pattern = "*.cs",
  callback = function()
    vim.b.visualvim_typed = vim.v.char:match("[%w_]") ~= nil and vim.fn.pumvisible() == 0
  end,
})

vim.api.nvim_create_autocmd("TextChangedI", {
  pattern = "*.cs",
  callback = function()
    if not vim.b.visualvim_typed then return end
    vim.b.visualvim_typed = false
    if vim.bo.filetype == "cs" and vim.fn.pumvisible() == 0 and not has_server() then
      local_items(false)
    end
  end,
})

local function request()
  if has_server() then
    vim.lsp.completion.get()
  elseif vim.bo.filetype == "cs" then
    local_items(true)
  else
    vim.api.nvim_feedkeys(vim.keycode("<C-x><C-n>"), "n", false)
  end
end

local function bind_keys(english)
  -- Some terminals reserve Ctrl+Space or translate it to a NUL byte.
  for _, key in ipairs({ "<C-Space>", "<C-@>", "<M-/>" }) do
    vim.keymap.set("i", key, request, { desc = english and "Show suggestions" or "Mostrar sugerencias" })
  end

  vim.keymap.set("i", "<CR>", function()
    if vim.fn.pumvisible() == 1 and vim.fn.complete_info({ "selected" }).selected >= 0 then
      return "<C-y>"
    end
    return "<CR>"
  end, { expr = true, desc = english and "Accept selection or insert newline" or "Aceptar selección o insertar salto de línea" })
end

return { convert = convert, bind_keys = bind_keys }
