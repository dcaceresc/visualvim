if vim.fn.has("nvim-0.12") == 0 then
  vim.api.nvim_err_writeln("VisualVim requiere Neovim 0.12 o posterior.")
  vim.cmd.cquit(1)
end

if vim.env.NVIM_APPNAME ~= "visualvim" then
  vim.api.nvim_err_writeln("Abre el perfil con bin/visualvim para separar los datos de Neovim.")
  vim.cmd.cquit(1)
end

local root = vim.fs.dirname(debug.getinfo(1, "S").source:sub(2))
vim.g.mapleader = " "
vim.o.termguicolors = true
vim.o.number = true
vim.o.relativenumber = true
vim.o.signcolumn = "auto:1-2"
vim.o.cmdheight = 0
vim.opt.wildoptions:append("pum")

local lockfile = vim.fs.joinpath(vim.fn.stdpath("state"), "lazy-lock.json")
local seed = vim.fs.joinpath(root, "lazy-lock.json")
if not vim.uv.fs_stat(lockfile) then
  vim.fn.mkdir(vim.fs.dirname(lockfile), "p")
  local ok, err = vim.uv.fs_copyfile(seed, lockfile, { excl = true })
  if not ok and not vim.uv.fs_stat(lockfile) then
    error("VisualVim no pudo instalar el lockfile: " .. err)
  end
end
local lazy_path = vim.fs.joinpath(vim.fn.stdpath("data"), "lazy", "lazy.nvim")
if not vim.uv.fs_stat(lazy_path) then
  local revision = vim.json.decode(table.concat(vim.fn.readfile(seed), "\n"))["lazy.nvim"].commit
  vim.fn.mkdir(vim.fs.dirname(lazy_path), "p")
  local staging = assert(vim.uv.fs_mkdtemp(lazy_path .. ".XXXXXX"))
  local function git(args)
    local result = vim.system(vim.list_extend({ "git" }, args), { text = true }):wait()
    if result.code ~= 0 then
      error(vim.trim(result.stderr or ""))
    end
  end
  local ok, err = pcall(function()
    git({ "clone", "--filter=blob:none", "https://github.com/folke/lazy.nvim.git", staging })
    git({ "-C", staging, "checkout", "--detach", revision })
    local moved, move_error = vim.uv.fs_rename(staging, lazy_path)
    if not moved and not vim.uv.fs_stat(lazy_path) then
      error(move_error)
    end
  end)
  vim.fn.delete(staging, "rf")
  if not ok then
    vim.api.nvim_err_writeln("VisualVim no pudo instalar lazy.nvim. " .. err)
    vim.cmd.cquit(1)
  end
end
vim.opt.rtp:prepend(lazy_path)

local function toggle_explorer()
  Snacks.explorer({ cwd = vim.fn.getcwd() })
end

local function edit_file()
  vim.api.nvim_feedkeys(":edit ", "n", false)
end

require("lazy").setup({
  spec = {
    {
      "folke/tokyonight.nvim",
      priority = 1000,
      config = function()
        vim.cmd.colorscheme("tokyonight")
      end,
    },
    {
      "folke/snacks.nvim",
      lazy = false,
      keys = { { "<leader>e", toggle_explorer, desc = "Explorar archivos" } },
      opts = {
        explorer = { enabled = true, replace_netrw = false },
        picker = {
          ui_select = false,
          sources = {
            explorer = {
              git_status = false,
              diagnostics = false,
              layout = { preset = "sidebar", layout = { position = "right" } },
            },
          },
        },
        dashboard = {
          enabled = true,
          preset = {
            header = "VisualVim",
            keys = {
              { icon = " ", key = "n", desc = "Nuevo archivo", action = ":enew" },
              { icon = " ", key = "e", desc = "Explorar archivos", action = toggle_explorer },
              {
                icon = " ",
                key = "o",
                desc = "Abrir archivo",
                action = edit_file,
              },
              { icon = " ", key = "q", desc = "Salir", action = ":qa" },
            },
          },
          sections = { { section = "header" }, { section = "keys", gap = 1, padding = 1 } },
        },
      },
    },
    {
      "akinsho/bufferline.nvim",
      lazy = false,
      keys = {
        { "[b", "<cmd>BufferLineCyclePrev<cr>", desc = "Pestaña anterior" },
        { "]b", "<cmd>BufferLineCycleNext<cr>", desc = "Pestaña siguiente" },
      },
      opts = {
        options = {
          mode = "buffers",
          always_show_bufferline = true,
          close_command = function(buf)
            Snacks.bufdelete(buf)
          end,
          right_mouse_command = function(buf)
            Snacks.bufdelete(buf)
          end,
          get_element_icon = function(item)
            return Snacks.util.icon(item.path, "file")
          end,
          custom_areas = {
            left = function()
              return { { text = " VisualVim ", fg = "#7aa2f7" } }
            end,
          },
        },
      },
    },
    {
      "folke/noice.nvim",
      dependencies = { "MunifTanjim/nui.nvim" },
      opts = {
        presets = { command_palette = true },
        messages = { enabled = false },
        notify = { enabled = false },
        lsp = {
          progress = { enabled = false },
          hover = { enabled = false },
          signature = { enabled = false },
          message = { enabled = false },
        },
      },
    },
    {
      "saghen/blink.cmp",
      lazy = false,
      opts = {
        enabled = function()
          return false
        end,
        fuzzy = { implementation = "lua" },
        cmdline = {
          keymap = { preset = "cmdline", ["<Right>"] = false, ["<Left>"] = false },
          completion = {
            list = { selection = { preselect = false } },
            menu = {
              auto_show = function()
                return vim.fn.getcmdtype() == ":"
              end,
            },
            ghost_text = { enabled = true },
          },
        },
      },
    },
    {
      "folke/which-key.nvim",
      opts = {
        preset = "helix",
        triggers = { { "<leader>", mode = "n" } },
      },
    },
    {
      "nvim-lualine/lualine.nvim",
      event = "VeryLazy",
      opts = {
        options = { theme = "tokyonight", globalstatus = true },
        sections = { lualine_b = {} },
      },
    },
  },
  lockfile = lockfile,
  install = { colorscheme = { "tokyonight", "habamax" } },
  checker = { enabled = false },
  change_detection = { enabled = false },
})
