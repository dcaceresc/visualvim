-- Keep user text out of the session metadata. Only the Rust host writes backups.
local api = vim.api
local saved = {}
local M = {}

local function snapshot(buf)
  local bo = vim.bo[buf]
  local name = api.nvim_buf_get_name(buf)
  if name == "" then name = vim.b[buf].visualvim_origin or "" end
  return vim.json.encode({
    version = 1, name = name, lines = api.nvim_buf_get_lines(buf, 0, -1, false),
    format = bo.fileformat, eol = bo.endofline, bom = bo.bomb, encoding = bo.fileencoding,
  })
end

function M.retire(buf, notify)
  if saved[buf] == nil then return end
  if not api.nvim_buf_is_loaded(buf) or not vim.bo[buf].buflisted or not vim.bo[buf].modified then
    notify("vv_backup", {buf})
    saved[buf] = nil
  end
end

local last = 0
function M.check(notify)
  if vim.env.VISUALVIM_NO_RECOVERY or vim.g.visualvim_recovery == false then return end
  local now = vim.uv.now()
  if now - last < (vim.g.visualvim_backup_interval or 1) * 1000 - 50 then return end
  last = now
  local live = {}
  for _, buf in ipairs(api.nvim_list_bufs()) do
    local bo = vim.bo[buf]
    if api.nvim_buf_is_loaded(buf) and bo.buflisted and bo.buftype == "" and bo.modified then
      live[buf] = true
      local tick = api.nvim_buf_get_changedtick(buf)
      if saved[buf] ~= tick then
        local ok, data = pcall(snapshot, buf)
        if ok then
          notify("vv_backup", {buf, data})
          saved[buf] = tick
        else
          notify("vv_backup_error", buf)
        end
      end
    end
  end
  for buf in pairs(saved) do
    if not live[buf] then
      notify("vv_backup", {buf})
      saved[buf] = nil
    end
  end
end

function VisualVimRetryBackup(buf)
  saved[buf] = false
end

function VisualVimRecover(raw)
  local data = vim.json.decode(raw)
  assert(data.version == 1 and vim.islist(data.lines))
  -- Never edit the original buffer, even if it is already open.
  local buf = api.nvim_create_buf(true, false)
  local bo = vim.bo[buf]
  vim.b[buf].visualvim_origin = data.name
  bo.fileformat = data.format
  bo.fileencoding = data.encoding
  bo.bomb = data.bom
  bo.endofline = data.eol
  bo.fixendofline = data.eol
  api.nvim_buf_set_lines(buf, 0, -1, false, data.lines)
  bo.modified = true
  api.nvim_set_current_buf(buf)
  saved[buf] = api.nvim_buf_get_changedtick(buf)
  return buf
end

return M
