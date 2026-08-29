local n, order_id, qty, name, addr = (table.unpack or unpack)(arg)
n = tonumber(n)

local svg = {}
svg[#svg + 1] = [[<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<svg
   width="1012" height="3550.6666666667" viewBox="0 0 759 2663"
   version="1.1" xmlns="http://www.w3.org/2000/svg" xmlns:svg="http://www.w3.org/2000/svg">
]]

local texts = {
  {'Order ID', order_id},
  {'Price', '168 RMB'},
  {'Quantity', qty},
  {'From', '上海'},
  {'Ship to', name},
  {'Address', addr},
  {'SN', string.format('1-%03d', n)},
}

for i, w in ipairs(texts) do
  local y = 1872.5 + (i - 1) * 20.98
  svg[#svg + 1] = string.format(
    [[<text style="font-family: 'Instrument Sans', 'Noto Sans CJK SC'; font-size: 16;" font-style="italic" letter-spacing="-1px" text-anchor="end" x="250" y="%g" xml:space="preserve">%s  ：</text>]],
    y, w[1])
  svg[#svg + 1] = string.format(
    [[<text style="font-family: 'Instrument Sans', 'Noto Sans CJK SC'; font-size: 16;" text-anchor="start" x="271" y="%g">%s</text>]],
    y, w[2])
end

svg[#svg + 1] = string.format([[
  <image x="0" y="174" href="images/a%s.png" />
  <image x="545" y="1842" href="images/b%s.png" />
]], (n - 1) % 9 + 1, (n - 1) % 5 + 1)

svg[#svg + 1] = [[</svg>]]

print(table.concat(svg, ''))
