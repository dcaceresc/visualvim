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

local function git_root()
  local cwd = vim.fn.getcwd()
  return vim.fs.root(0, ".git") or vim.fs.root(cwd, ".git") or cwd
end

if vim.fn.executable("lazygit") == 1 then
  vim.keymap.set("n", "<leader>gg", function()
    Snacks.lazygit({ cwd = git_root() })
  end, { desc = "LazyGit (raíz Git)" })
  vim.keymap.set("n", "<leader>gG", function()
    Snacks.lazygit()
  end, { desc = "LazyGit (directorio actual)" })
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
      keys = {
        { "<leader>e", toggle_explorer, desc = "Explorar archivos" },
        { "<leader>fg", function() Snacks.picker.git_files() end, desc = "Buscar archivos de Git" },
        { "<leader>gs", function() Snacks.picker.git_status() end, desc = "Estado de Git" },
        { "<leader>gS", function() Snacks.picker.git_stash() end, desc = "Stashes de Git" },
        { "<leader>gd", function() Snacks.picker.git_diff() end, desc = "Diff de Git por bloque" },
        { "<leader>gD", function() Snacks.picker.git_diff({ base = "origin", group = true }) end, desc = "Diff de Git con origin" },
        { "<leader>gl", function() Snacks.picker.git_log({ cwd = git_root() }) end, desc = "Historial de Git (raíz Git)" },
        { "<leader>gL", function() Snacks.picker.git_log() end, desc = "Historial de Git (directorio actual)" },
        { "<leader>gb", function() Snacks.picker.git_log_line() end, desc = "Historial de la línea" },
        { "<leader>gf", function() Snacks.picker.git_log_file() end, desc = "Historial del archivo" },
        { "<leader>gB", function() Snacks.gitbrowse() end, mode = { "n", "x" }, desc = "Abrir archivo en el remoto" },
        {
          "<leader>gY",
          function()
            Snacks.gitbrowse({
              open = function(url)
                vim.fn.setreg("+", url)
              end,
              notify = false,
            })
          end,
          mode = { "n", "x" },
          desc = "Copiar enlace al archivo en el remoto",
        },
      },
      opts = {
        explorer = { enabled = true, replace_netrw = false },
        picker = {
          ui_select = false,
          sources = {
            explorer = {
              git_status = true,
              diagnostics = false,
              layout = { preset = "sidebar", layout = { position = "right" } },
            },
          },
        },
        dashboard = {
          enabled = true,
          preset = {
            header = [[
██╗  ██╗██╗██████╗██╗ ██╗ ████╗ ██╗     ██╗  ██╗██╗███╗ ███╗
██║  ██║██║██╔═══╝██║ ██║██╔═██╗██║     ██║  ██║██║████╗███║
██║  ██║██║██████╗██║ ██║██████║██║     ██║  ██║██║██╔██╔██║
╚██╗██╔╝██║╚═══██║██║ ██║██╔═██║██║     ╚██╗██╔╝██║██║╚═╝██║
 ╚███╔╝ ██║██████║╚████╔╝██║ ██║██████╗  ╚███╔╝ ██║██║   ██║
  ╚══╝  ╚═╝╚═════╝ ╚═══╝ ╚═╝ ╚═╝╚═════╝   ╚══╝  ╚═╝╚═╝   ╚═╝
]],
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
      "lewis6991/gitsigns.nvim",
      event = { "BufReadPre", "BufNewFile" },
      opts = function()
        local sign = { text = "▎" }
        local deletion = { text = "" }
        local signs = {
          add = sign,
          change = sign,
          delete = deletion,
          topdelete = deletion,
          changedelete = sign,
        }
        Snacks.toggle({
          name = "Marcadores de Git",
          get = function()
            return require("gitsigns.config").config.signcolumn
          end,
          set = function(state)
            require("gitsigns").toggle_signs(state)
          end,
        }):map("<leader>uG")

        return {
          signs = vim.tbl_extend("force", signs, { untracked = sign }),
          signs_staged = signs,
          on_attach = function(buffer)
            local gs = require("gitsigns")
            local function map(mode, lhs, rhs, desc)
              vim.keymap.set(mode, lhs, rhs, { buffer = buffer, silent = true, desc = desc })
            end

            map("n", "]h", function()
              if vim.wo.diff then
                vim.cmd.normal({ "]c", bang = true })
              else
                gs.nav_hunk("next")
              end
            end, "Bloque siguiente")
            map("n", "[h", function()
              if vim.wo.diff then
                vim.cmd.normal({ "[c", bang = true })
              else
                gs.nav_hunk("prev")
              end
            end, "Bloque anterior")
            map("n", "]H", function() gs.nav_hunk("last") end, "Último bloque")
            map("n", "[H", function() gs.nav_hunk("first") end, "Primer bloque")
            map({ "n", "x" }, "<leader>ghs", ":Gitsigns stage_hunk<CR>", "Preparar bloque")
            map({ "n", "x" }, "<leader>ghr", ":Gitsigns reset_hunk<CR>", "Restaurar bloque")
            map("n", "<leader>ghS", gs.stage_buffer, "Preparar archivo")
            map("n", "<leader>ghu", gs.undo_stage_hunk, "Deshacer preparación del bloque")
            map("n", "<leader>ghR", gs.reset_buffer, "Restaurar archivo")
            map("n", "<leader>ghp", gs.preview_hunk_inline, "Previsualizar bloque")
            map("n", "<leader>ghb", function() gs.blame_line({ full = true }) end, "Ver autoría de la línea")
            map("n", "<leader>ghB", gs.blame, "Ver autoría del archivo")
            map("n", "<leader>ghd", gs.diffthis, "Comparar con el índice")
            map("n", "<leader>ghD", function() gs.diffthis("~") end, "Comparar con el commit anterior")
            map({ "o", "x" }, "ih", ":<C-U>Gitsigns select_hunk<CR>", "Seleccionar bloque")
          end,
        }
      end,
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
        spec = {
          { "<leader>f", group = "Buscar" },
          { "<leader>g", group = "Git", mode = { "n", "x" } },
          { "<leader>gh", group = "Bloques de cambios", mode = { "n", "x" } },
          { "<leader>u", group = "Interfaz" },
        },
      },
    },
    {
      "nvim-lualine/lualine.nvim",
      event = "VeryLazy",
      opts = {
        options = { theme = "tokyonight", globalstatus = true },
        sections = {
          lualine_b = { "branch" },
          lualine_x = {
            {
              "diff",
              source = function()
                local status = vim.b.gitsigns_status_dict
                if status then
                  return { added = status.added, modified = status.changed, removed = status.removed }
                end
              end,
            },
            "encoding",
            "fileformat",
            "filetype",
          },
        },
      },
    },
  },
  lockfile = lockfile,
  install = { colorscheme = { "tokyonight", "habamax" } },
  checker = { enabled = false },
  change_detection = { enabled = false },
})

local function has_easy_dotnet()
  local command = "dotnet-easydotnet"
  local cli_home = vim.env.DOTNET_CLI_HOME
  if not cli_home or cli_home == "" then
    cli_home = vim.uv.os_homedir()
  end
  local extension = vim.fn.has("win32") == 1 and ".exe" or ""
  return vim.fn.executable(command) == 1
    or (cli_home and vim.fn.executable(vim.fs.joinpath(cli_home, ".dotnet", "tools", command .. extension)) == 1)
end

local function install_easy_dotnet()
  local function notify(message, level, timeout)
    Snacks.notifier.notify(message, level, { id = "visualvim-easydotnet", timeout = timeout })
  end

  notify("Instalando EasyDotnet…", vim.log.levels.INFO, false)
  local ok, err = pcall(
    vim.system,
    { "dotnet", "tool", "install", "--global", "EasyDotnet" },
    { cwd = vim.fn.stdpath("state"), env = { DOTNET_NOLOGO = "1" }, text = true },
    vim.schedule_wrap(function(result)
      if has_easy_dotnet() then
        notify("EasyDotnet se instaló correctamente.", vim.log.levels.INFO)
        return
      end
      local details = vim.trim((result.stderr or "") .. "\n" .. (result.stdout or ""))
      notify("No se pudo completar la instalación de EasyDotnet.\n" .. details, vim.log.levels.ERROR, false)
    end)
  )
  if not ok then
    notify("No se pudo iniciar la instalación de EasyDotnet.\n" .. err, vim.log.levels.ERROR, false)
  end
end

local function offer_easy_dotnet()
  if has_easy_dotnet() then
    return
  end
  if vim.fn.executable("dotnet") == 0 then
    Snacks.notifier.notify(
      "EasyDotnet no está instalado. Instala el SDK de .NET para poder instalarlo desde VisualVim.",
      vim.log.levels.WARN
    )
    return
  end

  Snacks.picker.select({ "Ahora no", "Instalar" }, {
    prompt = "Falta EasyDotnet. ¿Instalarlo para tu usuario?",
  }, function(choice)
    if choice == "Instalar" and not has_easy_dotnet() then
      install_easy_dotnet()
    end
  end)
end

vim.api.nvim_create_autocmd("UIEnter", {
  once = true,
  desc = "Ofrecer la instalación de EasyDotnet",
  callback = function()
    vim.schedule(offer_easy_dotnet)
  end,
})
