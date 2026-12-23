local function render_blocks(blocks)
  local parts = {}
  for _, block in ipairs(blocks) do
    if block.t == 'BulletList' or block.t == 'OrderedList' then
      for i, item in ipairs(block.content) do
        local prefix = block.t == 'OrderedList' and (block.start + i - 1) .. '. ' or '• '
        parts[#parts + 1] = prefix .. render_blocks(item)
      end
    else
      local text = pandoc.write(pandoc.Pandoc({block}), 'gfm', {wrap_text = 'none'})
      parts[#parts + 1] = text:gsub('%s+$', ''):gsub('\r?\n', '<br>'):gsub('|', function()
        return '&#124;'
      end)
    end
  end
  return table.concat(parts, '<br>')
end

function Table(tbl)
  local width = #tbl.colspecs
  if width == 0 then return nil end
  local rows = {}
  local pending = {}
  local function append(source)
    for _, row in ipairs(source) do
      local cells, taken = {}, {}
      for col = 1, width do
        cells[col] = ''
        taken[col] = (pending[col] or 0) > 0
        pending[col] = math.max(0, (pending[col] or 0) - 1)
      end
      local col = 1
      for _, cell in ipairs(row.cells) do
        while col <= width and taken[col] do col = col + 1 end
        local last = col + cell.col_span - 1
        if last > width then return false end
        for slot = col, last do
          if taken[slot] then return false end
          pending[slot] = cell.row_span - 1
        end
        cells[col] = render_blocks(cell.contents)
        col = last + 1
      end
      rows[#rows + 1] = '| ' .. table.concat(cells, ' | ') .. ' |'
    end
    return true
  end
  if not append(tbl.head.rows) then return nil end
  if #rows == 0 then rows[1] = '| ' .. string.rep(' | ', width) end
  table.insert(rows, 2, '| ' .. string.rep('--- | ', width))
  for _, body in ipairs(tbl.bodies) do
    if not append(body.head) or not append(body.body) then return nil end
  end
  if not append(tbl.foot.rows) then return nil end
  local caption = render_blocks(tbl.caption.long)
  local markdown = table.concat(rows, '\n')
  if caption ~= '' then markdown = caption .. '\n\n' .. markdown end
  return pandoc.RawBlock('markdown', markdown)
end
