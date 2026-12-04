# OpenExam

本地优先的试卷 / 题库 / 讲义桌面应用，**纯 Rust + GPUI**，不套 WebView、不依赖服务端。

下载就能用：第一次启动会在本地自动建一份自己的 SQLite 库，不连服务器、不需要账号，也不依赖任何外部文件。

它是 [LeinExam](https://github.com/lein7x/LeinExam)（Next.js + sql.js 网页版）的桌面重写：界面沿用同一套 macOS 27 Liquid Glass 语言，库格式与网页版完全一致——想接旧数据时，打开那份 `.db` 就行，不用迁移。

## 为什么重写

网页版把整个库读进 `sql.js` 的内存，写回时整文件落盘，库到 150MB 就要担心浏览器内存。桌面版换成 `rusqlite`，按页读、按行写，还能拿到原生文件系统、原生窗口和更长的常驻时间。

桌面版不共享网页版的文件：它自己建库、自己存，两者互不影响；需要互通时手动打开对方那份 `.db`。

## 现在能做什么

- **首页**：试卷 / 题目 / 字数 / 知识点四张统计卡，题型与难度分布、学科分布、最近更新。
- **真题卷**：学段 + 学科筛选，虚拟列表；点开进整卷。
- **试卷详情**：元数据、题目卡、选项与答案折叠、来源跳转，一键全部加入试题篮。
- **选题**：跨试卷题目池，按学科 / 题型过滤，右侧试题篮（增删清空、合计题数与分值）。
- **我的组卷**：由试题篮一键生成，按学科分别写入 `cp_*` / `cq_*`，可打开、可删除。
- **讲义**：列表 + Markdown 预览（标题 / 列表 / 表格 / `{{封面占位}}`），导出 `.md`。
- **设置**：题库位置、在文件管理器中显示、重新加载、数据概览、快捷键、生成示例题库。
- **中文输入**：搜索框是完整的 `EntityInputHandler`，IME 组合文本、选区、Home/End、复制粘贴都通。

## 数据兼容

这是硬约束：网页版还会继续用，桌面版不能把库改坏。

- 表结构沿用：按学科分表 `p_<key>` / `q_<key>` / `cp_<key>` / `cq_<key>`，23 个学科 key 与原版一致；历史单表 `papers` / `questions` / `composed_papers` / `composed_questions` 也能读。
- 网页版的列是动态加的，所以读表前先 `PRAGMA table_info`，SELECT 用 `COALESCE(列, 兜底)` 生成，不假设列存在。
- 行数据统一落成 `serde_json::Map`，字段用 `row_str` / `row_i64` / `row_f64` / `row_list` 容错读取。
- `journal_mode=DELETE`，不用 WAL——这样网页版（`sql.js` 整文件读写）也能直接打开桌面版写过的库。
- 版本 0.1 只写组卷：试卷与题目只读，录题、改题留给后续阶段。
- 题目主键仍是 `(paper_id, number)`，试卷 `id` 仍是标题哈希，不引入 uuid。

## 构建

```bash
cargo run                   # 启动，首次运行自动建库
cargo run --bin seed_demo   # 可选：生成一份带示例数据的库
cargo run -- --db /path/to/library.db
```

### macOS

`cargo run` 直接可用，走 Metal；窗口是透明标题栏 + `Blurred` 背景。

### Linux

需要 X11 开发库和字体库：

```bash
# Debian / Ubuntu
sudo apt install libxkbcommon-dev libfontconfig-dev libx11-dev libxcb1-dev

# 只有运行库、没有开发软链时，手动补：
mkdir -p /tmp/gpui-libs
ln -sf /usr/lib/x86_64-linux-gnu/libxkbcommon.so.0     /tmp/gpui-libs/libxkbcommon.so
ln -sf /usr/lib/x86_64-linux-gnu/libxkbcommon-x11.so.0 /tmp/gpui-libs/libxkbcommon-x11.so
RUSTFLAGS="-L /tmp/gpui-libs" cargo build
```

另外 `Cargo.toml` 把 `libc` 锁在 `=0.2.174`：gpui 的依赖链里有 `xattr 0.2.3`，它引用 `libc::ENOATTR`，而 libc 0.2.191 删了这个常量。不锁会直接编译失败。

运行时还需要 Vulkan 驱动（Mesa 的 lavapipe 也能跑）。只有 Mesa GL 的容器里能编译，但窗口起不来，`Application::new()` 会在创建渲染器时退出。

### Windows

`gpui` 用默认特性即可，`cargo build` 后产物在 `target\release\openexam.exe`。

## 数据位置

- 默认库：`~/Documents/OpenExam/openexam.db`，首次启动自动创建（只有基础表，学科表按需建）
- 配置：`<config_dir>/OpenExam/config.json`（记住上次打开的库）、`basket.json`（试题篮）
- 讲义导出：`<库所在目录>/exports/<标题>.md`
- 示例库：`<config_dir>/OpenExam/示例题库/openexam.db`

每个库都是独立的普通 SQLite 文件，拷走就能带走全部数据；想改用别的库，设置页「打开题库…」或启动时 `--db` 指定即可。

仓库里不含任何 `.db`。`.gitignore` 挡掉了 `*.db` 及其 `-wal` / `-shm` 边车文件；`seed_demo` 只往配置目录写示例数据，目标已存在就报错，不会覆盖任何现有库。

## 测试

```bash
cargo test
```

`tests/roundtrip.rs` 跑一遍数据层闭环：建示例库 → 发现学科 → 读卷读题 → 选题 → 组卷 → 删除组卷 → 读讲义。

## 已知限制

- 公式暂不排版：`rich_text()` 只洗掉 `\(`、`\)`、`\[`、`\]`、`$` 定界符并保留 LaTeX 原文。后续接 [ratex-gpui](https://crates.io/crates/ratex-gpui) 做真正排版。
- 题干里的 `![](img://...)` 按纯文本显示，图片库还没做。
- 讲义只读预览，编辑仍在网页版。
- 0.1 不发任何网络请求。

## 目录

```
src/
  main.rs        窗口、标题栏、--db 参数
  app.rs         根实体：状态、加载、页面分发、侧栏/顶栏
  theme.rs       Liquid Glass 设计令牌
  icons.rs       自绘图标（canvas + PathBuilder）
  components.rs  面板 / 按钮 / chip / 搜索框 / 统计卡
  text_input.rs  单行 IME 输入
  models.rs      Row / SubjectDef / Paper / Question / Handout / Stats
  db.rs          rusqlite 兼容层：分表发现、动态列、读写、组卷落库
  seed.rs        示例题库
  pages/         home / papers / detail / pick / compose / handouts / settings
docs/ARCHITECTURE.md  模块映射、schema 兼容、阶段表
```

## 许可证

MIT，见 [LICENSE](LICENSE)。
