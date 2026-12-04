# OpenExam — 架构与迁移说明

这份文档回答三个问题：原版是怎么组织的、Rust 版对应到哪里、剩下的功能怎么按阶段补。

## 1. 原版（Next.js）是怎么跑的

- Next.js 16 App Router，`output: "export"`，产物在 `site/`，`serve.mjs` 托管。
- `page.tsx` 用 `next/dynamic(..., { ssr: false })` 加载 `shell.tsx`。**shell 不能参与 SSR**，否则 `document is not defined` 白屏——这是原仓库写进 AGENTS.md 的铁律。
- 路由是 HashRouter（`#/home`、`#/manage`、`#/pick`、`#/compose`、`#/handout`、`#/me`），没有服务端。
- 数据层 `src/sql/db.ts`：`sql.js` 把整个 `.db` 读进内存，业务直接跑 SQL；写入后防抖 2.5s，把内存库 `db.export()` 成字节写回文件。多标签页用 Web Locks 防互相覆盖。
- 表是按学科动态建的：`p_<key>`（试卷）、`q_<key>`（题目）、`cp_<key>` / `cq_<key>`（组卷与组卷题目）；历史单表 `papers` / `questions` / `composed_papers` / `composed_questions` 兼容读。
- 列也是动态加的（`_ensureTable` / `_ensureColumns`），所以任何 SELECT 都必须容忍缺列。

## 2. Rust 版的分层

```
main.rs            Application / Window / Titlebar / --db
  └ app.rs         OpenExamApp 实体（唯一状态源），页面分发，侧栏、顶栏、toast
      ├ pages/*    纯渲染函数，返回 impl IntoElement，不持有状态
      ├ components 无状态控件（panel / btn / chip / search_box / stat_card）
      ├ text_input 有状态的单行输入实体（IME / 选区 / 剪贴板）
      ├ models     Row(JSON Map) 与领域结构
      └ db.rs      rusqlite：发现学科、拼 SQL、读写、组卷落库
```

原则：

- **一个实体**。`OpenExamApp` 持有所有状态（当前页、当前库、当前筛选、试题篮、详情、讲义预览），页面只是 `&self` 的渲染函数。原版是 React 组件树各管各的 state，这里收敛成单一状态源，跨页跳转不用层层传 props。
- **页面不写库**。所有写操作都是 `OpenExamApp` 上的方法（`add_to_basket` / `compose_from_basket` / `delete_composed` / `export_handout`），页面只负责发事件。
- **数据行是 JSON**。`Row = serde_json::Map<String, Value>`，因为网页版的列是动态的、类型是松的（`score` 可能是 `"5"` 也可能是 `5`）。领域结构在读出时转换一次。
- **标识符白名单**。表名/列名拼进 SQL 前只允许 `[a-z0-9_]`，其余一律拒绝——表名来自学科 key，不能直接相信。

### 模块映射

| 原版（TS/React） | Rust 版 | 说明 |
| --- | --- | --- |
| `shell.tsx`（HashRouter + 侧栏） | `app.rs` 的 `Render` + `render_sidebar` | `Page` 枚举替代路由 |
| `home.tsx` | `pages/home.rs` | 统计卡、分布条、最近更新 |
| `manage.tsx` | `pages/papers.rs` | 学段/学科 chip + 虚拟列表 |
| `paper.tsx` | `pages/detail.rs` | 试卷详情、题目卡、加入试题篮 |
| `basket.tsx` / `basket-store.ts` | `LeinExam::basket` + `basket.json` | 试题篮跨启动保留 |
| `pick` 相关（manage 内的选题模式） | `pages/pick.rs` | 跨卷题目池 + 右侧篮 |
| `handout.tsx` / `handout-editor.tsx` | `pages/handouts.rs` | 0.1 只读预览；编辑留到 phase 3 |
| `profile-page.tsx` / `me` | `pages/settings.rs` | 库位置、概览、快捷键 |
| `sql/db.ts` | `db.rs` | 见下节 |
| `sql/fs.ts` | `app.rs` 的 `config_dir` / `load_db` | 原生文件系统，不需要 OPFS |
| `constants.tsx`（学科表） | `models.rs` 的 `SUBJECTS` | 23 个 key 原样保留 |
| `xxh3.ts` | 未实现 | 0.1 不建新试卷，所以不需要算标题哈希 |
| `md.tsx` | `pages/handouts.rs::md_line` | 极简 Markdown 行渲染，够预览用 |
| `icons.tsx`（lucide） | `icons.rs` | 手绘 18 个图标，canvas 路径 |

### 数据层细节

`Database` 的公开面：

```rust
open(path) -> Database          // journal_mode=DELETE，保证 sql.js 能整文件读
tables() / has_table(name)
columns(table) -> Vec<String>
discover_subjects() -> Vec<SubjectTables>
subject_tables(key) -> Option<SubjectTables>
papers() / all_papers()         // 按 updated_at 倒序
paper(key, id) / questions(key, paper_id)
composed_questions(key, paper_id)
question_bank(subject, qtype, search) -> Vec<Question>  // 带 paper_title
stats() -> Stats
handouts() / handout(id)
composed_papers() -> Vec<Paper>
save_composed(items) -> Paper   // CREATE cp_/cq_ + 插入
delete_composed(key, id)
```

关键实现点：

- `col_expr(table, col, fallback)`：先查 `PRAGMA table_info`，有这列就 `"col"`，没有就 `fallback` 字面量。所有 SELECT 都走它，所以“老库少列”“新库多列”都不会炸。
- `ident()`：`[a-z0-9_]` 白名单，非法直接 `anyhow::bail`。
- `query_rows()`：`rusqlite::types::Value` → `serde_json::Value`，BLOB 转成空串（0.1 不处理图片）。
- 组卷写入在一个事务里：`cp_<key>` 一行 + `cq_<key>` N 行，`number` 从 1 重排，`paper_id` 用新生成的 id。
- `journal_mode=DELETE`：这是给网页版留的兼容口，不要改成 WAL。

### 状态与交互

- 页面：`Home / Papers / Detail / Pick / Compose / Handouts / Settings`。
- 筛选：`subject_key`（真题卷）、`paper_stage`（全部/小学/初中/高中/竞赛）、`pick_subject` + `qtype`（选题）。
- 搜索：顶栏一个 `TextInput` 实体，`Entity<TextInput>` 存在 `OpenExamApp` 里；输入变化时 `cx.notify()`，`LeinExam::render` 里读 `content()` 过滤。搜索框只在 Papers / Pick 显示。
- 点击：所有闭包先 `let this = cx.entity()`，再 `this.update(cx, |app, cx| ...)`。不要在闭包里捕获 `&mut self`。
- 列表：试卷列表用 `uniform_list`（行高固定 68px）；题目卡高度不定，用普通 `div` + `overflow_y_scroll`。
- 图标：`icon(kind, size, color)`，24 网格坐标，`PathBuilder::stroke(1.6px)`，`window.paint_path`。不引入 SVG 依赖。
- 玻璃：GPUI 0.2 没有 backdrop blur，所以“玻璃”= 壁纸渐变 + 半透明白填充 + 顶部亮边 + 柔影。面板圆角 14、控件 8、浮层 18，跟原版令牌对齐。

## 3. 阶段表（parity）

| 阶段 | 范围 | 状态 |
| --- | --- | --- |
| 0 | 依赖可行性、Linux 链接坑、数据模型 | ✅ |
| 1 | 首页 / 真题卷 / 详情 / 选题 / 组卷 / 讲义预览 / 设置 | ✅ 0.1.0 |
| 2 | 公式排版（ratex-gpui）、题目卡内的图片与选项排版、搜索高亮 | 待做 |
| 3 | 录题 / 改题 / 批量导入 / 讲义编辑 | 待做 |
| 4 | 图片库、封面渲染、PDF/DOCX 导出、打印版式 | 待做 |
| 5 | 云同步 / 登录 / 分享 / 多端冲突处理（flock） | 待定 |

阶段 2 的公式：`ratex-gpui` 已在本地缓存（0.4.2），API 是 KaTeX 子集，能把 `\(...\)` 解析成布局树再画。接的时候只替换 `ui::rich_text`，题型卡、选项、解析三处会同时受益。

## 4. 已知限制

- **运行需要 Vulkan**：没有 Vulkan ICD 的环境（部分容器只有 Mesa GL）能编译、`seed_demo` 能跑，但 `Application::new()` 会在创建渲染器时退出，界面要有 GPU 驱动的机器。
- **中文断行**：GPUI 的 `line_height` + `whitespace_normal` 够用，但没有原版 CSS 的 `text-wrap: pretty`；长题干可能断得略硬。
- **Markdown**：讲义预览只处理标题/列表/表格/封面占位/代码围栏，不处理行内粗斜体与链接（原版 `md.tsx` 是完整渲染器）。
- **图片**：题干里的 `![](img://...)` 目前按纯文本显示，phase 4 接图片库。
- **无网络**：0.1 不发任何请求，纯本地。

## 5. 与网页版的关系

桌面版是独立客户端：首次启动在 `~/Documents/OpenExam/openexam.db` 建自己的库，不与网页版共享文件，也不依赖它存在。

库格式刻意保持一致，所以想接旧数据时可以直接打开网页版的 `leinexam.db`（设置页或 `--db`），不改一行 schema。两个客户端同时写同一份文件时没有锁保护，建议各用各的库，需要时再手动合并/导入。
