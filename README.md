# [en] Whirling Press · 飞旋印刷机

**_Whirling Press_** is a versatile VDP (variable data printing) tool. It produces a batch of specialized electronic document pages from a layout template and a spreadsheet, one page per row, with textual content, colours, and images filled in according to the row’s cells. Possible use cases include shipping labels, tickets, name tags, playing cards, etc.

It includes a graphical template editor with straightforward operation (drag positioning, undo/redo, column name autocomplete, etc.) and supports exporting to PDF or PNG. Experienced users may also find the command-line interface and the Typst source export functionality useful.

To build the program, run `cargo build --release` in the `whirl` subdirectory. Refer to [`docs/usage.md`](docs/usage.md) for usage instructions.

## Permit

The program source is distributed under the Mozilla Public License, version 2.0 (MPL-2.0). Refer to the [`COPYING`](COPYING) file for the full license text.

The sample labels are derived from work by [@SuAn](https://weibo.com/u/7630591892) and redistributed under the Creative Commons Attribution-NonCommercial-NoDerivative ([CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.en)) license. Remaining assets and documentation are redistributed under the Attribution-ShareAlike variant ([CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.en)). Refer to the website links for the license’s introduction and text.

Fonts follow their original creators’ licenses:
- Instrument Sans: SIL Open Font License Version 1.1; (C) Rodrigo Fuenzalida, Jordan Egstad 
- Noto: SIL Open Font License Version 1.1; (C) The Noto Project Authors
- Droid: Apache License, Version 2.0; (C) Steve Matteson
- Zhaohua Typewriter (朝華打字機): Free commercial permit (C) 特里王

---

# [zh] 飞旋印刷机 · Whirling Press

**飞旋印刷机**是一款灵活的个性化印刷（VDP）工具。它根据一份布局模板和一份数据表格，产生一批定制的电子文档页面，每行对应一页，文本内容、颜色与图像均按照该行的单元格内容填充。适用场景包括货运标签、票券、姓名标签、卡牌等。

程序内含一个图形化模板编辑器，操作简便（含拖动定位、撤销/重做、列名自动补全等功能），支持导出为 PDF 或 PNG。经验丰富的用户也可以利用命令行界面和 Typst 源码导出功能。

在 `whirl` 子目录中执行 `cargo build --release` 以构建程序。使用说明请参阅 [`docs/usage.md`](docs/usage.md)。

## 许可

程序源码按照 Mozilla 公共许可证 2.0 版（MPL-2.0）分发，许可证文本见 [`COPYING`](COPYING) 文件。

示例标签基于 [@SuAn](https://weibo.com/u/7630591892) 的作品修改，按照 Creative Commons 署名—非商业性使用—禁止演绎（[CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/deed.zh-hans)）许可证分发。其余资产及文档按照署名—相同方式共享（[CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.zh-hans)）许可证分发。许可证简介及文本见于对应的网站链接。

字体均依照原始作者的许可：
- Instrument Sans：SIL Open Font License Version 1.1; (C) Rodrigo Fuenzalida, Jordan Egstad 
- Noto：SIL Open Font License Version 1.1; (C) The Noto Project Authors
- Droid：Apache License, Version 2.0; (C) Steve Matteson
- 朝華打字機：免费商用授权 (C) 特里王
