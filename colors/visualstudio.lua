-- Visual Studio Dark, shared with the Rust host.
local path = vim.fs.joinpath(vim.fs.dirname(debug.getinfo(1, "S").source:sub(2)), "visualstudio.json")
local groups = vim.json.decode(table.concat(vim.fn.readfile(path), "\n"))
vim.o.background = "dark"
vim.cmd("highlight clear")
vim.g.colors_name = "visualstudio"
for name, attrs in pairs(groups) do
  vim.api.nvim_set_hl(0, name, attrs)
end
for name, target in pairs({
  NormalNC = "Normal", SnacksPickerListCursorLine = "PmenuSel",
  SnacksDashboardHeader = "DiagnosticInfo", SnacksDashboardKey = "DiagnosticInfo",
  SnacksDashboardDesc = "Normal", SnacksDashboardIcon = "Type",
  SnacksNormal = "NormalFloat", SnacksPickerTitle = "VisualVimFocus",
}) do
  vim.api.nvim_set_hl(0, name, { link = target })
end
