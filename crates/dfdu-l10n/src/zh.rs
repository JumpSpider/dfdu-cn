//! The static Chinese text, keyed by the id each call site passes to [`crate::t!`]. Keys are
//! `<area>.<thing>` (`help.group.navigate`, `col.size`, `confirm.trash`): an area is the
//! screen or feature the text shows on. A key with no entry here shows the English text.
//!
//! Entries are added with the batch that shows them; every key a `t!` call site uses has an
//! entry here.

/// The Chinese text of `key`, `None` when there is none.
pub(super) fn lookup(key: &str) -> Option<&'static str> {
    Some(match key {
        // Shared fragments and chrome.
        "ui.more" => " ↓ 更多 ",
        "ui.no_match" => " 无匹配",
        "empty.back_files" => "返回文件视图",
        "empty.parent_dir" => "上级目录",
        "word.at_least" => "至少 ",
        "word.about" => "大约 ",
        "noun.files" => "文件",
        "noun.copies" => "副本",
        "noun.items" => "项目",
        "col.path" => "路径",
        // Footer status of the session.
        "status.no_rules" => "无规则：清理视图需要分类",
        "status.dupes_stopped" => "重复：已停止比较",
        // The delete dialog's own status.
        "confirm.not_typed" => "未删除：输入 delete 以确认",
        "confirm.moving" => "正在移入回收站…",
        "confirm.staging" => "正在暂存…",
        "confirm.deleting" => "正在删除…",
        // The delete dialog.
        "confirm.title" => " 删除 ",
        "confirm.entries" => "{} 个条目",
        "confirm.q.trash" => " 将 {} 移入回收站？",
        "confirm.q.stage" => " 暂存 {} 以待删除？",
        "confirm.q.stage_undo" => " {} 秒后删除；在此之前 U 可恢复。",
        "confirm.q.permanent" => " 永久删除 {}？",
        "confirm.q.permanent_warn" => " 此操作无法撤销。",
        "confirm.at_least_scanning" => " 至少 {}（仍在扫描）",
        "confirm.inside_another" => "  位于另一已标记项内",
        "confirm.still_scanning" => "  仍在扫描：至少这么多",
        "confirm.and_more" => "  还有 {} 项",
        "confirm.total" => " {}  合计 · {} 项",
        "confirm.frees" => " 可释放 {}{}",
        "confirm.linked_out" => "被扫描外硬链接",
        "confirm.shared_out" => "与扫描外数据共享",
        "confirm.stays" => "；保留： ",
        "confirm.may_free_less_clones" => "；可能释放更少（克隆）",
        "confirm.may_free_less" => " 可能释放更少：其中 {} 也被扫描外使用。",
        "confirm.m.trash" => "回收站，可恢复",
        "confirm.m.stage" => "暂存后删除",
        "confirm.m.permanent" => "永久删除",
        "confirm.other.trash" => "移入回收站",
        "confirm.the_trash" => "回收站",
        "confirm.stage_word" => "暂存",
        "confirm.method" => " 方式：{}   ",
        "confirm.or_more" => " {} 及以上：需输入单词确认。",
        "confirm.still_scanning_or_more" => " 仍在扫描，可能 {} 及以上：需输入单词确认。",
        "confirm.type_word" => " 输入 ",
        "confirm.and_enter" => " 并按 Enter：",
        "confirm.cancel" => " 取消",
        "confirm.confirm_key" => " 确认   ",
        // The help overlay.
        "help.group.navigate" => "导航",
        "help.group.sort" => "排序",
        "help.group.display" => "显示",
        "help.group.act" => "操作",
        "help.group.panels" => "面板",
        "help.group.global" => "全局",
        "help.note.order" => "行在导航时保持顺序；最后一次按键后 1.5 秒重新排序，或按 S 立即重排。",
        "help.note.delete" => {
            "在删除对话框中，p 在回收站与永久删除之间切换，s 切换为暂存：立即改名搁置，一分钟后删除。U 恢复最近移入回收站或暂存的内容。"
        }
        "help.note.map" => {
            "在地图视图中，方向键和 hjkl 在图块间移动，Enter 放大，Backspace 或 < 缩小。图块保持位置直到行重新排序。"
        }
        "help.note.mouse" => {
            "鼠标：单击选中，双击打开，滚轮滚动。启用鼠标时按住 Shift 可在终端中选择文本（--no-mouse 可关闭）。"
        }
        "help.views_note" => {
            "视图：{}；{} 和 {} 在它们之间切换，{} 返回 {}。{} 显示当前目录；{} 显示整个扫描。"
        }
        "help.palette_only" => "（在命令面板中）",
        "help.counter" => "   {} / {}",
        "help.title" => " 按键 ",
        "help.search_hint" => " / 搜索 ",
        // Columns.
        "col.status.items" => "列：项目数与距上次扫描的变化",
        "col.status.items_mtime" => "列：项目数、修改时间与距上次扫描的变化",
        "col.status.none" => "列：仅大小与占比",
        // The command palette.
        "palette.theme" => "主题：{}",
        "palette.group.setting" => "设置",
        "palette.title" => " 命令 {}/{} ",
        // Go to folder.
        "goto.and_more" => " 还有 {} 项",
        "goto.mount_keys" => " ↑↓ 选择挂载点 · Tab 填入路径",
        "goto.asking" => " 正在询问主机…",
        "goto.note_full" => " Tab 补全 · Enter 前往 · 扫描范围外的文件夹会被扫描",
        "goto.note_enter" => " Enter 前往",
        "goto.title" => " 跳转到文件夹 ",
        // Type filter.
        "type_filter.prompt" => " 输入类型或扩展名：",
        "type_filter.reading" => " 读取中…",
        "type_filter.all" => "全部文件",
        "type_filter.title" => " 文件类型 ",
        "type_filter.title_with" => " 文件类型：{} ",
        // The error list.
        "error_list.nothing" => " 没有可列出的内容。",
        "error_list.keys" => " Enter 前往 · Esc 关闭",
        "error_list.first_shown" => " · 仅显示前 {} 项",
        "error_list.title" => " {} 未读取：{} ",
        // Mark by pattern.
        "mark_pattern.example" => " 例如 *.log 或 IMG_????.jpg",
        "mark_pattern.matched" => " 本目录 {} / {} 个名称匹配 · Enter 标记它们",
        "mark_pattern.title" => " 按模式标记 ",
        // The marks pane.
        "marks.no_marks_status" => "没有任何标记：在列表中用 {} 标记",
        "marks.marked_line" => "{} 个已标记，{}{}",
        "marks.would_free" => "可释放 {}{}",
        "marks.stays" => "；{} 保留",
        "marks.estimating" => "可释放：正在估算…",
        "marks.nothing_marked" => "没有任何标记。",
        "marks.empty_hint" => {
            "在列表中，{} 标记选中项，{} 标记一个范围；在这里，{} 反转当前目录的标记。切换目录时标记保留。"
        }
        "marks.title" => " 标记 ",
        // Largest files.
        "largest.reading" => " 正在读取 {} 下的文件…",
        "largest.desc" => "列出此目录之下任意深度的最大文件，无论多深。",
        "largest.none" => "{} 下没有文件。",
        "largest.found" => " · 最大的 {} / {} 个文件（位于 {}）",
        // Duplicates.
        "dupes.keep_hint" => "   {} 更改保留",
        "dupes.what_it_does" => "在扫描的任意位置查找内容完全相同的文件（{} 及以上的文件）。",
        "dupes.remote" => "它读取本机的文件，而此扫描是远程或来自文件：这里没有可比较的内容。",
        "dupes.busy" => "扫描仍在进行：完成后比较。",
        "dupes.counting" => "正在统计待比较的文件…",
        "dupes.no_size_match" => "没有两个同样大小的文件：没有可比较的内容。",
        "dupes.share_size" => {
            "{} 个文件与其他文件同大小。在你发起之前不会比较：比较需要读取文件，可能较慢。"
        }
        "dupes.compare_now" => "立即比较",
        "dupes.no_dupes" => "已比较的 {} 个文件之间没有重复。",
        "dupes.compare_again" => "重新比较",
        "dupes.skipped" => " · 跳过 {}",
        // The map view.
        "treemap.desc" => {
            "将此目录显示为按占用大小排布的瓦片；在选中的瓦片内，按 Enter 打开它指向的内容。"
        }
        "treemap.empty_dir" => "此目录为空。",
        "treemap.no_match_filter" => "没有匹配过滤条件的内容。",
        // Cleanup.
        "cleanup.view_desc" => {
            "列出整个扫描中规则识别出的内容（缓存、构建输出、依赖），按删除的安全性排列。"
        }
        "cleanup.nothing_yet" => "尚未匹配到内容；扫描仍在进行。",
        "cleanup.nothing_found" => "没有找到规则已知的内容。",
        "cleanup.run_it" => " 运行它  ",
        "cleanup.other_form" => " 其他形式  ",
        "cleanup.close" => " 关闭",
        "cleanup.would_run" => " 将运行 {}（只读模式下不会执行）。 ",
        "cleanup.runs" => " 运行 {}。 ",
        "cleanup.running" => " 运行中…",
        "cleanup.dry_run_ro" => " 以上是试运行；只读模式不会执行更多操作。 ",
        "cleanup.dry_run" => " 以上是试运行。 ",
        "cleanup.done" => " 完成；目录将重新扫描。",
        "cleanup.failed" => " 失败：{}",
        "cleanup.armed" => " 此形式删除的内容多于默认：再按 y 运行。",
        // The review summary bar.
        "review.summary" => " 已选 {} / {} · {} / {} {}",
        "review.delete_selected" => "{} 删除选中 ",
        // Details, debug, footer and copy status.
        "details.title" => " 详情 ",
        "debug.title" => " 调试 ",
        "footer.deleting" => "正在删除 {}/{}…",
        "footer.putting_back" => "正在恢复…",
        "selected.nothing" => "没有选中的内容可复制",
        "selected.copied" => "已复制 {}（经终端，OSC 52）",
        _ => return None,
    })
}
