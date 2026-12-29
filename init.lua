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
vim.opt.rtp:prepend(root)
vim.cmd.colorscheme("visualstudio")
local function status_colors(group)
  local hl = vim.api.nvim_get_hl(0, { name = group, link = false })
  return { fg = string.format("#%06x", hl.fg), bg = string.format("#%06x", hl.bg) }
end
local status_theme = {}
local brand_color = status_colors("TabLineFill").fg
for mode, group in pairs({
  normal = "VisualVimFocus", insert = "VisualVimPressed", visual = "Visual",
  replace = "VisualVimDebug", command = "VisualVimFocus", inactive = "StatusLineNC",
}) do
  status_theme[mode] = { a = status_colors(group), b = status_colors("StatusLineNC"), c = status_colors("StatusLine") }
end

local function toggle_explorer()
  Snacks.explorer({ cwd = vim.t.visualvim_project or vim.fn.getcwd() })
end

local function edit_file()
  vim.api.nvim_feedkeys(":edit ", "n", false)
end

local function prompt_project()
  vim.api.nvim_feedkeys(":OpenProject ", "n", false)
end

local opened_projects = {}

local function set_project(name)
  local path = vim.fs.normalize(vim.fn.fnamemodify(name, ":p"), { expand_env = false })
  if vim.fn.isdirectory(path) == 0 then
    vim.notify("No se encontró la carpeta del proyecto: " .. path, vim.log.levels.WARN)
    return
  end

  local ok, err = pcall(vim.cmd.tcd, { args = { path }, magic = { file = false } })
  if not ok then
    vim.notify("No se pudo abrir el proyecto.\n" .. err, vim.log.levels.ERROR)
    return
  end

  vim.t.visualvim_project = path
  opened_projects[path] = true
  return path
end

local function open_project(name)
  local path = set_project(name)
  if not path then
    return
  end

  local explorer = Snacks.picker.get({ source = "explorer" })[1]
  if explorer then
    if explorer:cwd() ~= path then
      explorer:set_cwd(path)
      explorer:find()
    end
    explorer:focus("list")
  else
    toggle_explorer()
  end
end

local function project_items(opts)
  local items, seen = {}, {}
  local function add(path)
    if path and not seen[path] and vim.fn.isdirectory(path) == 1 then
      seen[path] = true
      items[#items + 1] = { file = path, text = path, dir = true }
    end
  end

  local function scan(path, depth)
    for _, marker in ipairs(opts.patterns) do
      if vim.uv.fs_stat(vim.fs.joinpath(path, marker)) then
        add(path)
        return
      end
    end
    if depth > 0 then
      for name, kind in vim.fs.dir(path) do
        if kind == "directory" and name:sub(1, 1) ~= "." then
          scan(vim.fs.joinpath(path, name), depth - 1)
        end
      end
    end
  end

  for _, path in ipairs(opts.projects) do
    add(path)
  end
  for _, file in ipairs(vim.v.oldfiles) do
    if vim.uv.fs_stat(file) then
      add(vim.fs.root(file, ".git"))
    end
  end
  for _, path in ipairs(opts.dev) do
    scan(path, opts.max_depth - 1)
  end
  return items
end

local function pick_project()
  local dev = vim.tbl_filter(function(path)
    return vim.fn.isdirectory(path) == 1
  end, vim.tbl_map(vim.fs.normalize, { "~/dev", "~/projects", "~/source" }))
  local projects = vim.tbl_keys(opened_projects)
  local current = vim.fs.root(0, ".git") or vim.fs.root(vim.fn.getcwd(), ".git")
  if current and not opened_projects[current] then
    projects[#projects + 1] = current
  end

  local open_path_key = { "open_project_path", mode = { "n", "i" } }
  local opts = {
    title = "Proyectos",
    dev = dev,
    projects = projects,
    max_depth = 3,
    win = {
      input = {
        keys = {
          ["<c-o>"] = open_path_key,
          ["<c-t>"] = {
            function(picker)
              picker:close()
              vim.schedule(function()
                vim.cmd.tabnew()
                pick_project()
              end)
            end,
            mode = { "n", "i" },
          },
        },
      },
      list = { keys = { ["<c-o>"] = open_path_key } },
    },
    actions = {
      tcd = function(_, item)
        if item then
          set_project(item.file)
        end
      end,
      open_project_path = function(picker)
        picker:close()
        vim.schedule(prompt_project)
      end,
    },
    confirm = function(picker, item)
      if item then
        picker:close()
        vim.schedule(function() open_project(item.file) end)
      end
    end,
  }
  if #dev == 0 or (vim.fn.executable("fd") == 0 and vim.fn.executable("fdfind") == 0) then
    opts.finder = project_items
  end
  Snacks.picker.projects(opts)
end

vim.api.nvim_create_user_command("OpenProject", function(opts)
  if opts.fargs[1] then
    open_project(opts.fargs[1])
  else
    pick_project()
  end
end, { nargs = "?", complete = "dir", desc = "Abrir proyecto" })

local function git_root()
  local project = vim.t.visualvim_project
  if project then
    return vim.fs.root(project, ".git") or project
  end

  local cwd = vim.fn.getcwd()
  return vim.fs.root(0, ".git") or vim.fs.root(cwd, ".git") or cwd
end

local function is_solution(path)
  return path:lower():match("%.slnx?$") ~= nil
end

local function is_dotnet_project(path)
  local extension = path:lower():match("%.(%a+)$")
  return extension == "csproj" or extension == "fsproj" or extension == "vbproj"
end

local function dotnet_root()
  return vim.t.visualvim_project
    or vim.fs.root(0, is_solution)
    or vim.fs.root(0, is_dotnet_project)
    or git_root()
end

local function find_files()
  Snacks.picker.files({ cwd = vim.t.visualvim_project or git_root(), title = "Buscar archivos" })
end

local function find_text()
  if vim.fn.executable("rg") == 0 then
    vim.notify("Instala ripgrep (rg) para buscar texto en el proyecto.", vim.log.levels.WARN)
    return
  end

  Snacks.picker.grep({
    cwd = vim.t.visualvim_project or git_root(),
    title = "Buscar texto",
    regex = false,
  })
end

local function status_action(label, action)
  return {
    function() return label end,
    on_click = function(_, _, button)
      if button == "l" then
        vim.schedule(action)
      end
    end,
  }
end

local function dotnet_tool(command)
  local executable = vim.fn.exepath(command)
  if executable ~= "" then
    return executable
  end

  local cli_home = vim.env.DOTNET_CLI_HOME
  if not cli_home or cli_home == "" then
    cli_home = vim.uv.os_homedir()
  end
  if cli_home then
    executable = vim.fn.exepath(vim.fs.joinpath(cli_home, ".dotnet", "tools", command))
    if executable ~= "" then
      return executable
    end
  end
end

local function setup_easy_dotnet(_, opts)
  local function setup()
    local executable = dotnet_tool("dotnet-easydotnet")
    if not executable then
      return false
    end

    if vim.fn.executable("dotnet-easydotnet") == 0 then
      local separator = vim.fn.has("win32") == 1 and ";" or ":"
      vim.env.PATH = vim.fs.dirname(executable) .. separator .. (vim.env.PATH or "")
    end
    require("easy-dotnet").setup(opts)
    return true
  end

  if not setup() then
    vim.api.nvim_create_user_command("Dotnet", function(command)
      if setup() then
        vim.cmd.Dotnet({ args = command.fargs })
      else
        vim.notify("Instala EasyDotnet con dotnet tool install --global EasyDotnet.", vim.log.levels.WARN)
      end
    end, { nargs = "?" })
  end
end

local easy_dotnet_root
local switching_easy_dotnet = false
local function easy_dotnet_command(args)
  if switching_easy_dotnet then
    vim.notify("EasyDotnet está cambiando de proyecto.", vim.log.levels.INFO)
    return
  end

  local path = vim.fs.normalize(dotnet_root())
  local changing_project = easy_dotnet_root and easy_dotnet_root ~= path
  local dap = package.loaded.dap
  if changing_project and dap and dap.session() then
    vim.notify("Detén la depuración antes de ejecutar otro proyecto.", vim.log.levels.WARN)
    return
  end

  if vim.fs.normalize(vim.fn.getcwd()) ~= path then
    vim.cmd.tcd({ args = { path }, magic = { file = false } })
  end

  local function run()
    easy_dotnet_root = path
    vim.cmd.Dotnet({ args = { args } })
  end

  local rpc = package.loaded["easy-dotnet.rpc.rpc"]
  if changing_project and rpc and rpc.global_rpc_client:get_state() ~= "Stopped" then
    local tab = vim.api.nvim_get_current_tabpage()
    switching_easy_dotnet = true
    rpc.global_rpc_client:stop(function()
      switching_easy_dotnet = false
      if vim.api.nvim_get_current_tabpage() == tab and vim.fs.normalize(vim.fn.getcwd()) == path then
        run()
      end
    end)
  else
    run()
  end
end

for command, action in pairs({ DotnetRun = "run", DotnetBuild = "build", DotnetTest = "test", DotnetDebug = "debug" }) do
  vim.api.nvim_create_user_command(command, function()
    easy_dotnet_command(action)
  end, { desc = "EasyDotnet " .. action })
end

local roslyn = dotnet_tool("roslyn-language-server")
if roslyn then
  vim.lsp.config("roslyn_ls", {
    cmd = { roslyn, "--stdio", "--autoLoadProjects" },
    filetypes = { "cs" },
    root_dir = function(bufnr, on_dir)
      local solution = vim.fs.root(bufnr, is_solution)
      local project = solution or vim.fs.root(bufnr, function(name)
        return name:match("%.csproj$") ~= nil
      end)
      if project then
        on_dir(project)
      end
    end,
    handlers = {
      ["workspace/projectInitializationComplete"] = function()
        return vim.NIL
      end,
    },
  })
  vim.lsp.enable("roslyn_ls")
end

local function code_navigation(method, pick)
  return function()
    local bufnr = vim.api.nvim_get_current_buf()
    if #vim.lsp.get_clients({ bufnr = bufnr, method = method }) > 0 then
      pick()
      return
    end

    local message = "No hay un servidor de lenguaje activo con esta función para el archivo."
    if vim.bo[bufnr].filetype == "cs" and not roslyn then
      message = "Instala Roslyn con: dotnet tool install --global roslyn-language-server --prerelease"
    end
    vim.notify(message, vim.log.levels.WARN, { title = "VisualVim" })
  end
end

local definition = "textDocument/definition"
local references = "textDocument/references"
local goto_definition = code_navigation(definition, function()
  Snacks.picker.lsp_definitions({ title = "Definiciones", include_current = true })
end)
local show_references = code_navigation(references, function()
  Snacks.picker.lsp_references({
    title = "Referencias",
    include_current = true,
    include_declaration = false,
    auto_confirm = false,
  })
end)

vim.api.nvim_create_autocmd("LspAttach", {
  group = vim.api.nvim_create_augroup("VisualVimCodeNavigation", { clear = true }),
  callback = function(event)
    local client = vim.lsp.get_client_by_id(event.data.client_id)
    if client:supports_method(definition, event.buf) then
      vim.keymap.set("n", "gd", goto_definition, { buffer = event.buf, desc = "Ir a la definición" })
    end
    if client:supports_method(references, event.buf) then
      vim.keymap.set("n", "grr", show_references, { buffer = event.buf, desc = "Ver referencias" })
    end
  end,
})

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
      "folke/snacks.nvim",
      lazy = false,
      dependencies = {
        { "nvim-mini/mini.icons", branch = "stable", opts = {} },
      },
      keys = {
        { "<leader>e", toggle_explorer, desc = "Explorar archivos" },
        { "<leader>p", pick_project, desc = "Proyectos" },
        { "<leader>cd", goto_definition, desc = "Ir a la definición" },
        { "<leader>cr", show_references, desc = "Ver referencias" },
        { "<leader>ff", find_files, desc = "Buscar archivos" },
        {
          "<leader>fg",
          function() Snacks.picker.git_files({ cwd = vim.t.visualvim_project }) end,
          desc = "Buscar archivos de Git",
        },
        { "<leader>fp", pick_project, desc = "Proyectos" },
        { "<leader>fw", find_text, desc = "Buscar texto" },
        { "<leader>rr", "<cmd>DotnetRun<cr>", desc = "Ejecutar proyecto .NET" },
        { "<leader>rb", "<cmd>DotnetBuild<cr>", desc = "Compilar solución o proyecto .NET" },
        { "<leader>rt", "<cmd>DotnetTest<cr>", desc = "Ejecutar pruebas .NET" },
        {
          "<leader>ro",
          function() Snacks.terminal({ cwd = vim.t.visualvim_project or git_root() }) end,
          desc = "Abrir terminal del proyecto",
        },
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
              { icon = " ", key = "p", desc = "Proyectos", action = pick_project },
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
      "GustavEikaas/easy-dotnet.nvim",
      cmd = "Dotnet",
      dependencies = { "nvim-lua/plenary.nvim", "mfussenegger/nvim-dap", "folke/snacks.nvim" },
      opts = {
        picker = "snacks",
        lsp = { enabled = false },
        projx_lsp = { enabled = false },
        enable_filetypes = false,
        csproj_mappings = false,
        fsproj_mappings = false,
        auto_bootstrap_namespace = { enabled = false },
        test_runner = { auto_start_testrunner = false },
        debugger = {
          engine = "netcoredbg",
          console = "integratedTerminal",
          auto_register_dap = true,
          mem_cpu_usage = false,
        },
      },
      config = setup_easy_dotnet,
    },
    {
      "mfussenegger/nvim-dap",
      keys = {
        {
          "<F5>",
          function()
            local dap = require("dap")
            if dap.session() then
              dap.continue()
            else
              easy_dotnet_command("debug")
            end
          end,
          desc = "Iniciar o continuar la depuración",
        },
        { "<S-F5>", function() require("dap").terminate() end, desc = "Detener la depuración" },
        { "<F10>", function() require("dap").step_over() end, desc = "Avanzar una línea" },
        { "<F11>", function() require("dap").step_into() end, desc = "Entrar en la llamada" },
        { "<S-F11>", function() require("dap").step_out() end, desc = "Salir de la llamada" },
        { "<leader>db", function() require("dap").toggle_breakpoint() end, desc = "Punto de interrupción" },
        { "<leader>dx", function() require("dap").terminate() end, desc = "Detener la depuración" },
        { "<leader>dp", function() easy_dotnet_command("debug profile") end, desc = "Depurar con perfil" },
        { "<leader>da", function() easy_dotnet_command("debug attach") end, desc = "Adjuntar al proceso .NET" },
        {
          "<leader>dv",
          function()
            local widgets = require("dap.ui.widgets")
            widgets.centered_float(widgets.scopes)
          end,
          desc = "Ver variables locales",
        },
        {
          "<leader>ds",
          function()
            local widgets = require("dap.ui.widgets")
            widgets.centered_float(widgets.frames)
          end,
          desc = "Ver pila de llamadas",
        },
        { "<leader>dr", function() require("dap").repl.toggle() end, desc = "Consola de depuración" },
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
              return { { text = " VisualVim ", fg = brand_color } }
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
          { "<leader>c", group = "Código" },
          { "<leader>d", group = "Depurar" },
          { "<leader>f", group = "Buscar" },
          { "<leader>g", group = "Git", mode = { "n", "x" } },
          { "<leader>gh", group = "Bloques de cambios", mode = { "n", "x" } },
          { "<leader>r", group = "Ejecutar" },
          { "<leader>u", group = "Interfaz" },
        },
      },
    },
    {
      "nvim-lualine/lualine.nvim",
      event = "VeryLazy",
      opts = {
        options = { theme = status_theme, globalstatus = true },
        sections = {
          lualine_b = {
            status_action("Proyecto", pick_project),
            "branch",
            status_action("Archivos", find_files),
            status_action("Texto", find_text),
          },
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
  performance = { rtp = { paths = { root } } },
  install = { colorscheme = { "visualstudio" } },
  checker = { enabled = false },
  change_detection = { enabled = false },
})

local function has_easy_dotnet()
  return dotnet_tool("dotnet-easydotnet") ~= nil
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
